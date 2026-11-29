#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::{
    fs,
    path::PathBuf,
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver, Sender},
    thread,
};

const EMBEDDED_ENGINE: &[u8] = include_bytes!("../assets/tacon.exe");
const ENGINE_NAME: &str = "tacon.exe";
const GAME_EXE: &str = "game_scarlett_master.exe";
const LOG_NAME: &str = "infinixwix-launch.log";

#[derive(Default)]
struct InfinixWixApp {
    game_folder: Option<PathBuf>,
    status: String,
    running: bool,
    rx: Option<Receiver<String>>,
    show_about: bool,
}

impl InfinixWixApp {
    fn start_engine(&mut self) {
        let Some(folder) = self.game_folder.clone() else {
            self.status = "Primero selecciona la carpeta del juego.".into();
            return;
        };

        let game_exe = folder.join(GAME_EXE);

        if !game_exe.is_file() {
            let message = format!(
                "FALTAN ARCHIVOS EN EL DIRECTORIO\nNo se encontró: {}",
                GAME_EXE
            );

            self.status = message.clone();

            let log_path = folder.join(LOG_NAME);
            let _ = fs::write(
                &log_path,
                format!(
                    "INFINIXWIX - REGISTRO DE DIAGNÓSTICO\n\
                     ERROR: FALTAN ARCHIVOS EN EL DIRECTORIO\n\
                     Archivo requerido: {}\n\
                     Carpeta seleccionada: {}\n",
                    GAME_EXE,
                    folder.display()
                ),
            );

            return;
        }

        let engine_path = folder.join(ENGINE_NAME);

        if engine_path.exists() {
            self.status =
                "Ya existe un archivo temporal tacon.exe en esa carpeta. Ciérralo o elimínalo antes de continuar."
                    .into();
            return;
        }

        if let Err(e) = fs::write(&engine_path, EMBEDDED_ENGINE) {
            self.status = format!("No se pudo preparar el ejecutable: {e}");
            return;
        }

        let (tx, rx): (Sender<String>, Receiver<String>) = mpsc::channel();
        self.rx = Some(rx);
        self.running = true;
        self.status = "Abriendo el lanzador... Espera mientras se comprueba el resultado.".into();

        thread::spawn(move || {
            let result = Command::new(&engine_path)
                .current_dir(&folder)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .creation_flags_no_window()
                .output();

            let (message, log_contents) = match result {
                Ok(output) => {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    let stderr = String::from_utf8_lossy(&output.stderr);

                    let combined = format!("{}\n{}", stdout, stderr);
                    let lower = combined.to_lowercase();

                    let missing_dll = lower.contains(".dll")
                        && (
                            lower.contains("not found")
                            || lower.contains("missing")
                            || lower.contains("could not be found")
                            || lower.contains("no se encuentra")
                            || lower.contains("no se pudo encontrar")
                            || lower.contains("failed to load")
                            || lower.contains("unable to load")
                        );

                    let message = if missing_dll {
                        "FALTAN DLL EN EL DIRECTORIO\n\
                         Se detectó un posible archivo DLL faltante. Revisa el registro de diagnóstico."
                            .to_string()
                    } else if output.status.success() {
                        format!(
                            "El lanzador terminó correctamente ({}). Si el juego no abrió, revisa los archivos necesarios.",
                            output.status
                        )
                    } else {
                        format!(
                            "El lanzador terminó con errores Faltan DLL en el directorio ({}). Revisa el registro de diagnóstico.",
                            output.status
                        )
                    };

                    let log = format!(
                        "INFINIXWIX - REGISTRO DE DIAGNÓSTICO\n\
                         Archivo temporal: {}\n\
                         Carpeta seleccionada: {}\n\
                         Resultado: {}\n\
                         Faltan DLL detectadas: {}\n\n\
                         --- SALIDA DEL MOTOR ---\n{}\n\
                         --- ERRORES DEL MOTOR ---\n{}\n",
                        engine_path.display(),
                        folder.display(),
                        output.status,
                        if missing_dll { "SÍ" } else { "NO" },
                        stdout,
                        stderr
                    );

                    (message, log)
                }

                Err(e) => {
                    let missing_dll = e.raw_os_error() == Some(126);

                    let message = if missing_dll {
                        "FALTAN DLL EN EL DIRECTORIO\n\
                         Windows no pudo cargar una biblioteca DLL necesaria."
                            .to_string()
                    } else {
                        format!(
                            "Windows no pudo abrir el lanzador: {e}. Comprueba los archivos necesarios."
                        )
                    };

                    let log = format!(
                        "INFINIXWIX - REGISTRO DE DIAGNÓSTICO\n\
                         Archivo temporal: {}\n\
                         Carpeta seleccionada: {}\n\
                         Error al iniciar: {}\n\
                         Código de error de Windows: {:?}\n\
                         FALTAN DLL EN EL DIRECTORIO: {}\n",
                        engine_path.display(),
                        folder.display(),
                        e,
                        e.raw_os_error(),
                        if missing_dll { "SÍ" } else { "NO" }
                    );

                    (message, log)
                }
            };

            let log_path = folder.join(LOG_NAME);

            let final_message = match fs::write(&log_path, log_contents) {
                Ok(()) => format!(
                    "{}\nRegistro guardado en: {}",
                    message,
                    log_path.display()
                ),
                Err(e) => format!(
                    "{}\nNo se pudo guardar el registro: {}",
                    message,
                    e
                ),
            };

            let _ = tx.send(final_message);

            thread::sleep(std::time::Duration::from_secs(5));
            let _ = fs::remove_file(&engine_path);
        });
    }
}

#[cfg(windows)]
trait HiddenConsole {
    fn creation_flags_no_window(&mut self) -> &mut Self;
}

#[cfg(windows)]
impl HiddenConsole for Command {
    fn creation_flags_no_window(&mut self) -> &mut Self {
        use std::os::windows::process::CommandExt;
        self.creation_flags(0x08000000)
    }
}

#[cfg(not(windows))]
trait HiddenConsole {
    fn creation_flags_no_window(&mut self) -> &mut Self;
}

#[cfg(not(windows))]
impl HiddenConsole for Command {
    fn creation_flags_no_window(&mut self) -> &mut Self {
        self
    }
}

impl eframe::App for InfinixWixApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(rx) = &self.rx {
            if let Ok(message) = rx.try_recv() {
                self.status = message;
                self.running = false;
                self.rx = None;
            }
        }

        if ctx.input(|i| i.key_pressed(egui::Key::F1)) {
            self.status = "F1: acceso directo a los ajustes del lanzador.".into();
        }

        if ctx.input(|i| i.key_pressed(egui::Key::F3)) {
            self.status = "F3: acceso directo al estado del lanzador.".into();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(12.0);

            ui.horizontal(|ui| {
                ui.heading(
                    egui::RichText::new("infinixwiX")
                        .size(30.0)
                        .strong(),
                );

                ui.label(
                    egui::RichText::new("BETA")
                        .color(egui::Color32::from_rgb(57, 255, 136))
                        .strong(),
                );
            });

            ui.label("Lanzador independiente");
            ui.add_space(20.0);

            ui.group(|ui| {
                ui.heading("Seleccionar juego");
                ui.add_space(8.0);

                if ui.button("📁  Seleccionar carpeta del juego").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.game_folder = Some(path);
                        self.status =
                            "Carpeta del juego seleccionada. Listo para iniciar.".into();
                    }
                }

                if let Some(path) = &self.game_folder {
                    ui.label("Ubicación seleccionada:");
                    ui.label(egui::RichText::new(path.display().to_string()).small());

                    let valid = path.join(GAME_EXE).is_file();

                    ui.label(if valid {
                        egui::RichText::new("✓ Listo para iniciar")
                            .color(egui::Color32::LIGHT_GREEN)
                    } else {
                        egui::RichText::new("FALTAN ARCHIVOS EN EL DIRECTORIO")
                            .color(egui::Color32::YELLOW)
                    });
                } else {
                    ui.label("Selecciona la ubicación del juego para continuar.");
                }

                ui.add_space(12.0);

                let can_launch = self.game_folder.is_some() && !self.running;

                if ui
                    .add_enabled(
                        can_launch,
                        egui::Button::new("▶  ABRIR LANZADOR"),
                    )
                    .clicked()
                {
                    self.start_engine();
                }

                ui.add_space(8.0);

                if ui.button("ⓘ  ACERCA DE INFINIXWIX").clicked() {
                    self.show_about = true;
                }
            });

            if self.show_about {
                egui::Window::new("ACERCA DE INFINIXWIX")
                    .collapsible(false)
                    .resizable(true)
                    .default_width(430.0)
                    .open(&mut self.show_about)
                    .show(ctx, |ui| {
                        ui.heading("infinixwiX BETA");
                        ui.label("Un lanzador de escritorio ligero e independiente.");
                        ui.separator();

                        ui.heading("Desarrollador");
                        ui.label("MR-Rodolfo");

                        ui.hyperlink_to(
                            "Repositorio oficial de GitHub",
                            "https://github.com/MR-Rodolfo/infinixwiX",
                        );

                        ui.add_space(8.0);

                        ui.heading("Requisitos mínimos de compatibilidad");
                        ui.label("• Windows 10 o Windows 11 (64 bits)");
                        ui.label("• Procesador compatible con AVX2");
                        ui.label("• 32 GB de RAM");
                        ui.label("• Almacenamiento SSD");
                        ui.label("• NVIDIA GeForce RTX con un controlador reciente");
                        ui.label("• Generación de fotogramas: RTX serie 40 o superior; multiplicadores mayores requieren RTX serie 50");

                        ui.add_space(8.0);

                        ui.heading("Créditos y licencia");
                        ui.label("Incluye un componente integrado basado en un proyecto de código abierto.");
                        ui.label("Licencia del componente: GPL-3.0-or-later");
                        ui.label("infinixwiX es un lanzador independiente.");

                        ui.add_space(6.0);

                        ui.label(
                            egui::RichText::new(
                                "Los requisitos se basan en las notas de compatibilidad del proyecto de origen."
                            )
                            .small()
                            .color(egui::Color32::GRAY),
                        );
                    });
            }

            ui.add_space(14.0);

            ui.group(|ui| {
                ui.heading("Atajos de teclado");
                ui.label("F1  ·  Ajustes (cuando la ventana está enfocada)");
                ui.label("F3  ·  Estado (cuando la ventana está enfocada)");
            });

            ui.add_space(14.0);

            ui.group(|ui| {
                ui.heading("Estado");

                if self.running {
                    ui.colored_label(
                        egui::Color32::LIGHT_GREEN,
                        "Proceso del lanzador en ejecución",
                    );
                }

                ui.label(&self.status);
            });

            ui.add_space(12.0);
            ui.separator();

            ui.label(
                egui::RichText::new(
                    "infinixwiX comprueba la ubicación seleccionada. Si ocurre un error, revisa infinixwix-launch.log en esa carpeta."
                )
                .small()
                .color(egui::Color32::GRAY),
            );
        });

        ctx.request_repaint_after(std::time::Duration::from_millis(150));
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([760.0, 600.0])
            .with_min_inner_size([600.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "infinixwiX BETA",
        options,
        Box::new(|_cc| {
            Ok(Box::new(InfinixWixApp {
                status: "Listo. Selecciona la carpeta del juego para comenzar.".into(),
                ..Default::default()
            }))
        }),
    )
}