// infinixwiX - Lanzador para Windows (C++98, compatible con Dev-C++ / MinGW)
// Creado por xyvenqorix (MR Rodolfo). Licencia MIT. Hecho con ayuda de Claude (Anthropic).
//
// ===== PERSONALIZA ESTAS LINEAS =====
#define NOMBRE_APP   L"infinixwiX"
#define VERSION_APP  L"1.0"
#define EXE_OBJETIVO L"programa.exe"   // programa que se inicia dentro de la carpeta elegida
// Archivos que deben existir en la carpeta (agrega los que necesites):
static const wchar_t* ARCHIVOS[] = { EXE_OBJETIVO /*, L"otra.dll", L"datos\\config.ini" */ };
// ====================================

#include <windows.h>
#include <shlobj.h>
#include <stdio.h>
#include <wchar.h>

#define ID_CARPETA 101
#define ID_ELEGIR  102
#define ID_INICIAR 103
#define ID_ACERCA  104
#define ID_ESTADO  105

static HWND hCarpeta, hEstado, hVentana;
static wchar_t carpeta[MAX_PATH];
static wchar_t iniRuta[MAX_PATH * 2];

static bool Existe(const wchar_t* ruta) { return GetFileAttributesW(ruta) != INVALID_FILE_ATTRIBUTES; }

static void Unir(wchar_t* dest, int n, const wchar_t* a, const wchar_t* b) {
    int l = (int)wcslen(a);
    if (l > 0 && (a[l - 1] == L'\\' || a[l - 1] == L'/')) _snwprintf(dest, n, L"%ls%ls", a, b);
    else _snwprintf(dest, n, L"%ls\\%ls", a, b);
    dest[n - 1] = 0;
}

static const wchar_t* PrimerFaltante() {
    static wchar_t ruta[MAX_PATH * 2];
    for (size_t i = 0; i < sizeof(ARCHIVOS) / sizeof(ARCHIVOS[0]); i++) {
        Unir(ruta, MAX_PATH * 2, carpeta, ARCHIVOS[i]);
        if (!Existe(ruta)) return ARCHIVOS[i];
    }
    return NULL;
}

static void ActualizarEstado() {
    if (carpeta[0] == 0) { SetWindowTextW(hEstado, L"Elige la carpeta donde est\u00E1 el programa."); return; }
    const wchar_t* f = PrimerFaltante();
    if (f) {
        wchar_t m[512];
        _snwprintf(m, 511, L"Falta el archivo: %ls", f);
        m[511] = 0;
        SetWindowTextW(hEstado, m);
    } else SetWindowTextW(hEstado, L"Todo listo. Pulsa \u00ABIniciar\u00BB.");
}

static void GuardarCarpeta() { WritePrivateProfileStringW(L"config", L"carpeta", carpeta, iniRuta); }
static void CargarCarpeta() { GetPrivateProfileStringW(L"config", L"carpeta", L"", carpeta, MAX_PATH, iniRuta); }

static void LiberarPidl(LPITEMIDLIST p) {
    typedef void (WINAPI *FnFree)(LPVOID);
    HMODULE h = LoadLibraryW(L"ole32.dll");
    if (h) {
        FnFree f = (FnFree)GetProcAddress(h, "CoTaskMemFree");
        if (f) f(p);
        FreeLibrary(h);
    }
}

static void ElegirCarpeta() {
    BROWSEINFOW bi;
    wchar_t nombre[MAX_PATH], ruta[MAX_PATH];
    ZeroMemory(&bi, sizeof(bi));
    bi.hwndOwner = hVentana;
    bi.pszDisplayName = nombre;
    bi.lpszTitle = L"Elige la carpeta donde est\u00E1 el programa:";
    bi.ulFlags = BIF_RETURNONLYFSDIRS;
    LPITEMIDLIST pidl = SHBrowseForFolderW(&bi);
    if (!pidl) return;
    if (SHGetPathFromIDListW(pidl, ruta)) {
        wcsncpy(carpeta, ruta, MAX_PATH - 1);
        carpeta[MAX_PATH - 1] = 0;
        SetWindowTextW(hCarpeta, carpeta);
        GuardarCarpeta();
    }
    LiberarPidl(pidl);
    ActualizarEstado();
}

static void Iniciar() {
    wchar_t msg[2048], ruta[MAX_PATH * 2];
    if (carpeta[0] == 0) {
        MessageBoxW(hVentana, L"No has elegido ninguna carpeta.\n\nPulsa \u00ABElegir carpeta...\u00BB y selecciona la carpeta donde est\u00E1 el programa.", NOMBRE_APP, MB_OK | MB_ICONWARNING);
        return;
    }
    if (!Existe(carpeta)) {
        _snwprintf(msg, 2047, L"La carpeta ya no existe:\n\n  %ls\n\nElige otra con \u00ABElegir carpeta...\u00BB.", carpeta);
        msg[2047] = 0;
        MessageBoxW(hVentana, msg, NOMBRE_APP, MB_OK | MB_ICONWARNING);
        return;
    }
    const wchar_t* f = PrimerFaltante();
    if (f) {
        Unir(ruta, MAX_PATH * 2, carpeta, f);
        _snwprintf(msg, 2047,
            L"No se encontr\u00F3 el archivo:\n\n  %ls\n\nSe busc\u00F3 en:\n\n  %ls\n\n"
            L"Qu\u00E9 puedes hacer:\n"
            L"1) Comprueba que elegiste la carpeta correcta.\n"
            L"2) Verifica que el archivo no se haya borrado o movido (a veces el antivirus lo aparta).\n"
            L"3) Pulsa \u00ABElegir carpeta...\u00BB y selecciona la carpeta donde est\u00E1 el programa.",
            f, ruta);
        msg[2047] = 0;
        MessageBoxW(hVentana, msg, L"Archivo no encontrado", MB_OK | MB_ICONERROR);
        return;
    }
    Unir(ruta, MAX_PATH * 2, carpeta, EXE_OBJETIVO);
    HINSTANCE r = ShellExecuteW(hVentana, L"open", ruta, NULL, carpeta, SW_SHOWNORMAL);
    if ((INT_PTR)r <= 32) {
        _snwprintf(msg, 2047,
            L"No se pudo iniciar el programa (c\u00F3digo %d).\n\nArchivo:\n  %ls\n\n"
            L"Prueba ejecutarlo a mano: clic derecho > Ejecutar como administrador.",
            (int)(INT_PTR)r, ruta);
        msg[2047] = 0;
        MessageBoxW(hVentana, msg, L"No se pudo iniciar", MB_OK | MB_ICONERROR);
    } else SetWindowTextW(hEstado, L"Programa iniciado.");
}

static void Acerca() {
    wchar_t msg[1024];
    _snwprintf(msg, 1023,
        L"%ls  v%ls\n\nCreado por xyvenqorix (MR Rodolfo)\nWeb: xyvenqorix.vercel.app\n"
        L"Contacto: +5356639178\nCorreo: rodolfofixcel@gmail.com\nGitHub: github.com/MR-Rodolfo\n\n"
        L"Hecho con la ayuda de Claude (Anthropic).\nLicencia: MIT.\n\n"
        L"\u00BFQuieres abrir la web de xyvenqorix?",
        NOMBRE_APP, VERSION_APP);
    msg[1023] = 0;
    if (MessageBoxW(hVentana, msg, L"Acerca de", MB_YESNO | MB_ICONINFORMATION) == IDYES)
        ShellExecuteW(hVentana, L"open", L"https://xyvenqorix.vercel.app", NULL, NULL, SW_SHOWNORMAL);
}

static HWND Crear(HWND padre, const wchar_t* clase, const wchar_t* texto, DWORD estilo, DWORD ex, int x, int y, int w, int h, int id) {
    HWND c = CreateWindowExW(ex, clase, texto, WS_CHILD | WS_VISIBLE | estilo, x, y, w, h, padre, (HMENU)(INT_PTR)id, GetModuleHandleW(NULL), NULL);
    SendMessageW(c, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
    return c;
}

static LRESULT CALLBACK Proc(HWND h, UINT m, WPARAM w, LPARAM l) {
    switch (m) {
    case WM_CREATE:
        hVentana = h;
        Crear(h, L"STATIC", L"Carpeta del programa:", 0, 0, 14, 14, 420, 18, 0);
        hCarpeta = Crear(h, L"EDIT", carpeta, ES_READONLY | ES_AUTOHSCROLL, WS_EX_CLIENTEDGE, 14, 36, 328, 24, ID_CARPETA);
        Crear(h, L"BUTTON", L"Elegir carpeta...", WS_TABSTOP | BS_PUSHBUTTON, 0, 350, 35, 96, 26, ID_ELEGIR);
        hEstado = Crear(h, L"STATIC", L"", 0, 0, 14, 74, 432, 36, ID_ESTADO);
        Crear(h, L"BUTTON", L"Iniciar", WS_TABSTOP | BS_DEFPUSHBUTTON, 0, 14, 128, 210, 42, ID_INICIAR);
        Crear(h, L"BUTTON", L"Acerca de", WS_TABSTOP | BS_PUSHBUTTON, 0, 236, 128, 210, 42, ID_ACERCA);
        ActualizarEstado();
        return 0;
    case WM_COMMAND:
        switch (LOWORD(w)) {
        case ID_ELEGIR:  ElegirCarpeta(); break;
        case ID_INICIAR: Iniciar(); break;
        case ID_ACERCA:  Acerca(); break;
        }
        return 0;
    case WM_DESTROY:
        PostQuitMessage(0);
        return 0;
    }
    return DefWindowProcW(h, m, w, l);
}

int WINAPI WinMain(HINSTANCE hi, HINSTANCE, LPSTR, int show) {
    GetModuleFileNameW(NULL, iniRuta, MAX_PATH * 2);
    wchar_t* p = wcsrchr(iniRuta, L'.');
    if (p) wcscpy(p, L".ini"); else wcscat(iniRuta, L".ini");
    CargarCarpeta();

    WNDCLASSW wc;
    ZeroMemory(&wc, sizeof(wc));
    wc.lpfnWndProc = Proc;
    wc.hInstance = hi;
    wc.hCursor = LoadCursor(NULL, IDC_ARROW);
    wc.hIcon = LoadIcon(NULL, IDI_APPLICATION);
    wc.hbrBackground = (HBRUSH)(COLOR_BTNFACE + 1);
    wc.lpszClassName = L"infinixwiXWnd";
    RegisterClassW(&wc);

    DWORD estilo = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    RECT r = { 0, 0, 460, 185 };
    AdjustWindowRect(&r, estilo, FALSE);
    int ww = r.right - r.left, hh = r.bottom - r.top;
    int x = (GetSystemMetrics(SM_CXSCREEN) - ww) / 2, y = (GetSystemMetrics(SM_CYSCREEN) - hh) / 2;
    HWND v = CreateWindowW(wc.lpszClassName, NOMBRE_APP, estilo, x, y, ww, hh, NULL, NULL, hi, NULL);
    ShowWindow(v, show);
    UpdateWindow(v);

    MSG msg;
    while (GetMessageW(&msg, NULL, 0, 0)) {
        if (!IsDialogMessageW(v, &msg)) { TranslateMessage(&msg); DispatchMessageW(&msg); }
    }
    return (int)msg.wParam;
}
