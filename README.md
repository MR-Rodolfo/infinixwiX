
<div align="center">

# infinixwiX

**Aplicación para Windows desarrollada en Rust.**

[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?logo=windows)](#requisitos)
[![Rust](https://img.shields.io/badge/Hecho%20con-Rust-orange?logo=rust)](#compilar)
[![Arquitectura](https://img.shields.io/badge/Arquitectura-x64-blue)](#requisitos)
[![Licencia](https://img.shields.io/badge/Licencia-GPL--3.0-blue.svg)](LICENSE)
[![Estado](https://img.shields.io/badge/Estado-En%20desarrollo-yellow)](#)

</div>

---

## Licencia

infinixwiX se distribuye bajo la licencia **GNU General Public License v3.0 o posterior (GPL-3.0-or-later)**.

Consulta el archivo [LICENSE](LICENSE) para conocer los términos completos.

Los componentes de terceros conservan sus propias licencias y avisos de copyright.

## Informar de un problema

¿El programa se cierra, no inicia o muestra un error?

Antes de informar de un problema, adjunta el registro de ejecución:

`infinixwix-launch.log`

También indica:

- Versión de Windows (10 u 11).
- Procesador (CPU).
- Tarjeta gráfica (GPU).
- Memoria RAM instalada.
- Versión de infinixwiX utilizada.
- Qué estabas haciendo cuando ocurrió el problema.

Sin el registro y los datos del sistema, será más difícil encontrar la causa.

## Requisitos

| Componente | Requisito |
|---|---|
| Sistema operativo | Windows 10 / 11 |
| Arquitectura | x64 |
| Procesador | CPU compatible con 64 bits |
| Memoria RAM | 4 GB como referencia inicial |
| Almacenamiento | Espacio libre para los archivos del programa |
| Dependencias | DLL y componentes requeridos por el juego |

Los requisitos son orientativos y pueden variar según el juego y el equipo.

## Inicio rápido

1. Descarga la versión disponible en **Releases**.
2. Extrae los archivos descargados.
3. Coloca los archivos necesarios en sus directorios correspondientes.
4. Ejecuta `infinixwiX.exe`.
5. Sigue las indicaciones que aparezcan en pantalla.

**Importante:** Este repositorio no contiene archivos del juego. Debes proporcionar tus propios archivos obtenidos legalmente.

## Archivos y directorios

| Archivo | Función |
|---|---|
| `infinixwiX.exe` | Aplicación principal |
| `infinixwix-launch.log` | Registro de ejecución y errores |

No cambies los nombres de los archivos que necesita el programa.

## Problemas conocidos y soluciones

### FALTAN DLL EN EL DIRECTORIO

Comprueba que las bibliotecas DLL requeridas estén presentes en los directorios correspondientes.

### El programa no inicia

- Comprueba que los archivos necesarios estén presentes.
- Revisa las notificaciones de seguridad de Windows.
- Comprueba las dependencias del programa.
- Consulta el archivo de registro.

## Compilar desde el código fuente

Necesitas:

- Rust.
- Cargo.
- MinGW-w64.
- Objetivo de compilación Windows GNU x64.

En PowerShell:

```powershell
$env:PATH = "C:\msys64\mingw64\bin;$env:PATH"

cargo clean

cargo build --release --target x86_64-pc-windows-gnu
```

El ejecutable generado estará en:

`target\ x86_64-pc-windows-gnu\release\`

## Aviso legal

infinixwiX es un proyecto independiente.

- No está afiliado, patrocinado ni respaldado por los desarrolladores o distribuidores del juego.
- Las marcas, nombres y materiales de terceros pertenecen a sus respectivos propietarios.
- Este repositorio no proporciona autorización para distribuir contenido protegido por derechos de autor.
- El usuario es responsable de utilizar copias legítimas de los archivos que proporcione.
- El software se proporciona «tal como está», sin garantías de ningún tipo.
- La compatibilidad puede variar según el equipo y las dependencias instaladas.

## Créditos

Gracias a los desarrolladores de Rust y a las personas que contribuyen al software de código abierto.

Repositorio:

https://github.com/MR-Rodolfo/infinixwiX

---

<div align="center">

**infinixwiX**

*Proyecto independiente para Windows.*

</div>
