# infinixwiX

Lanzador sencillo para Windows, hecho en **C++ en un solo archivo** y pensado para compilarse fácil con **Dev-C++**.

## Qué hace

- **Elegir carpeta...**: eliges la carpeta donde está tu programa. La app la recuerda la próxima vez (guarda un archivo `infinixwiX.ini` junto al `.exe`).
- **Iniciar**: comprueba que estén los archivos necesarios y ejecuta el programa.
- **Mensajes en español**: si falta un archivo, te dice cuál falta, en qué carpeta lo buscó y qué puedes hacer.
- **Acerca de**: muestra los datos del creador y abre su web.

## Cómo compilarlo con Dev-C++

1. Abre Dev-C++ y ve a **Archivo → Nuevo → Proyecto**.
2. Elige **Windows Application** (proyecto C++) y ponle nombre.
3. Abre `main.cpp`, borra todo su contenido y pega el de `infinixwiX.cpp`.
4. Pulsa **F11** (Compilar y ejecutar). El `.exe` queda en la carpeta del proyecto.

Si prefieres compilarlo como archivo suelto, agrega `-mwindows` a las opciones del linker para que no abra la ventana negra de consola.

## Cómo personalizarlo

Las primeras líneas de `infinixwiX.cpp` son las que cambias:

```cpp
#define NOMBRE_APP   L"infinixwiX"
#define VERSION_APP  L"1.0"
#define EXE_OBJETIVO L"programa.exe"   // programa que se inicia
static const wchar_t* ARCHIVOS[] = { EXE_OBJETIVO /*, L"otra.dll" */ };
```

- `EXE_OBJETIVO`: el nombre del programa que quieres lanzar.
- `ARCHIVOS`: la lista de archivos que deben existir en la carpeta. Agrega los que necesites.

## Cómo se usa

1. Abre `infinixwiX.exe`.
2. Pulsa **Elegir carpeta...** y selecciona la carpeta donde está tu programa.
3. Pulsa **Iniciar**.

Si sale "No se encontró el archivo", revisa que elegiste la carpeta correcta y que el antivirus no haya movido el archivo.

## Creador

Hecho por **xyvenqorix** (MR Rodolfo).

- Web: https://xyvenqorix.vercel.app
- Contacto: +5356639178
- Correo: rodolfofixcel@gmail.com
- GitHub: https://github.com/MR-Rodolfo

Hecho con la ayuda de Claude (Anthropic).

## Licencia

MIT. Mira el archivo [LICENSE](LICENSE).
