#![windows_subsystem = "windows"]
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::OsStr;
use std::mem::{size_of, zeroed};
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

type BOOL = i32;
type UINT = u32;
type DWORD = u32;
type WORD = u16;
type WCHAR = u16;
type LONG = i32;
type ULONG_PTR = usize;
type LPARAM = isize;
type WPARAM = usize;
type LRESULT = isize;
type HANDLE = *mut core::ffi::c_void;
type HWND = *mut core::ffi::c_void;
type HINSTANCE = *mut core::ffi::c_void;
type HMENU = *mut core::ffi::c_void;
type HICON = *mut core::ffi::c_void;
type HCURSOR = *mut core::ffi::c_void;
type HBRUSH = *mut core::ffi::c_void;
type HDC = *mut core::ffi::c_void;
type HBITMAP = *mut core::ffi::c_void;
type HGDIOBJ = *mut core::ffi::c_void;
type HFONT = *mut core::ffi::c_void;
type HMONITOR = *mut core::ffi::c_void;
type HPEN = *mut core::ffi::c_void;
type COLORREF = u32;
type ATOM = u16;
type WNDPROC = Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>;

const WS_POPUP: DWORD = 0x80000000;
const WS_VISIBLE: DWORD = 0x10000000;
const WS_EX_TOPMOST: DWORD = 0x00000008;
const WS_EX_TRANSPARENT: DWORD = 0x00000020;
const WS_EX_TOOLWINDOW: DWORD = 0x00000080;
const WS_EX_NOACTIVATE: DWORD = 0x08000000;
const MOD_SHIFT: UINT = 0x0004;
const MOD_NOREPEAT: UINT = 0x4000;

const WM_DESTROY: UINT = 0x0002;
const WM_PAINT: UINT = 0x000F;
const WM_SETCURSOR: UINT = 0x0020;
const WM_KEYDOWN: UINT = 0x0100;
const WM_COMMAND: UINT = 0x0111;
const WM_MOUSEMOVE: UINT = 0x0200;
const WM_LBUTTONDOWN: UINT = 0x0201;
const WM_LBUTTONUP: UINT = 0x0202;
const WM_LBUTTONDBLCLK: UINT = 0x0203;
const WM_RBUTTONDOWN: UINT = 0x0204;
const WM_RBUTTONUP: UINT = 0x0205;
const WM_HOTKEY: UINT = 0x0312;
const WM_APP: UINT = 0x8000;
const WM_TRAYICON: UINT = WM_APP + 1;

const PM_REMOVE: UINT = 0x0001;

const VK_RETURN: usize = 0x0D;
const VK_ESCAPE: usize = 0x1B;
const VK_SNAPSHOT: UINT = 0x2C;
const VK_1: usize = 0x31;
const VK_2: usize = 0x32;
const VK_NUMPAD1: usize = 0x61;
const VK_NUMPAD2: usize = 0x62;

const HOTKEY_ID: i32 = 9001;
const HOTKEY_ID_QUICK_FULL: i32 = 9002;
const TRAY_ICON_ID: UINT = 1;

const IDM_FULLSCREEN: usize = 101;
const IDM_REGION: usize = 102;
const IDM_OPEN_DIR: usize = 103;
const IDM_SETTINGS: usize = 104;
const IDM_EXIT: usize = 105;

const NIM_ADD: DWORD = 0x00000000;
const NIM_MODIFY: DWORD = 0x00000001;
const NIM_DELETE: DWORD = 0x00000002;
const NIF_MESSAGE: UINT = 0x00000001;
const NIF_ICON: UINT = 0x00000002;
const NIF_TIP: UINT = 0x00000004;
const NIF_INFO: UINT = 0x00000010;
const NIIF_NONE: DWORD = 0x00000000;
const NIIF_WARNING: DWORD = 0x00000002;
const NIIF_ERROR: DWORD = 0x00000003;

const MF_STRING: UINT = 0x0000;
const MF_SEPARATOR: UINT = 0x0800;
const TPM_RIGHTBUTTON: UINT = 0x0002;
const TPM_BOTTOMALIGN: UINT = 0x0020;

const SM_XVIRTUALSCREEN: i32 = 76;
const SM_YVIRTUALSCREEN: i32 = 77;
const SM_CXVIRTUALSCREEN: i32 = 78;
const SM_CYVIRTUALSCREEN: i32 = 79;

const SRCCOPY: DWORD = 0x00CC0020;
const CF_BITMAP: UINT = 2;
const MONITOR_DEFAULTTONEAREST: DWORD = 2;
const ERROR_ALREADY_EXISTS: DWORD = 183;

const IDC_ARROW: usize = 32512;
const IDC_HAND: usize = 32649;
const IDC_CROSS: usize = 32515;
const IDI_APPLICATION: usize = 32512;

const SW_SHOW: i32 = 5;
const SW_HIDE: i32 = 0;

const TRANSPARENT_BK: i32 = 1;
const DT_CENTER: UINT = 0x0001;
const DT_VCENTER: UINT = 0x0004;
const DT_SINGLELINE: UINT = 0x0020;
const PS_SOLID: i32 = 0;

const AC_SRC_OVER: u8 = 0x00;

const ERROR_SUCCESS_GDIPLUS: i32 = 0;
const BI_RGB: DWORD = 0;
const DIB_RGB_COLORS: UINT = 0;

const BAR_W: i32 = 372;
const BAR_H: i32 = 56;

#[repr(C)]
#[derive(Clone, Copy)]
struct POINT {
    x: LONG,
    y: LONG,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RECT {
    left: LONG,
    top: LONG,
    right: LONG,
    bottom: LONG,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
    time: DWORD,
    pt: POINT,
}

#[repr(C)]
struct WNDCLASSW {
    style: UINT,
    lpfnWndProc: WNDPROC,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: HINSTANCE,
    hIcon: HICON,
    hCursor: HCURSOR,
    hbrBackground: HBRUSH,
    lpszMenuName: *const WCHAR,
    lpszClassName: *const WCHAR,
}

#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    fErase: BOOL,
    rcPaint: RECT,
    fRestore: BOOL,
    fIncUpdate: BOOL,
    rgbReserved: [u8; 32],
}

#[repr(C)]
struct GUID {
    Data1: u32,
    Data2: u16,
    Data3: u16,
    Data4: [u8; 8],
}

#[repr(C)]
struct NOTIFYICONDATAW {
    cbSize: DWORD,
    hWnd: HWND,
    uID: UINT,
    uFlags: UINT,
    uCallbackMessage: UINT,
    hIcon: HICON,
    szTip: [WCHAR; 128],
    dwState: DWORD,
    dwStateMask: DWORD,
    szInfo: [WCHAR; 256],
    uTimeoutOrVersion: UINT,
    szInfoTitle: [WCHAR; 64],
    dwInfoFlags: DWORD,
    guidItem: GUID,
    hBalloonIcon: HICON,
}

#[repr(C)]
struct MONITORINFO {
    cbSize: DWORD,
    rcMonitor: RECT,
    rcWork: RECT,
    dwFlags: DWORD,
}

#[repr(C)]
struct ICONINFO {
    fIcon: BOOL,
    xHotspot: DWORD,
    yHotspot: DWORD,
    hbmMask: HBITMAP,
    hbmColor: HBITMAP,
}

#[repr(C)]
struct BITMAPINFOHEADER {
    biSize: DWORD,
    biWidth: LONG,
    biHeight: LONG,
    biPlanes: WORD,
    biBitCount: WORD,
    biCompression: DWORD,
    biSizeImage: DWORD,
    biXPelsPerMeter: LONG,
    biYPelsPerMeter: LONG,
    biClrUsed: DWORD,
    biClrImportant: DWORD,
}

#[repr(C)]
struct BITMAPINFO {
    bmiHeader: BITMAPINFOHEADER,
    bmiColors: [DWORD; 1],
}

#[repr(C)]
struct GdiplusStartupInput {
    GdiplusVersion: u32,
    DebugEventCallback: *const core::ffi::c_void,
    SuppressBackgroundThread: BOOL,
    SuppressExternalCodecs: BOOL,
}

#[repr(C)]
struct BLENDFUNCTION {
    BlendOp: u8,
    BlendFlags: u8,
    SourceConstantAlpha: u8,
    AlphaFormat: u8,
}

#[repr(C)]
struct SYSTEMTIME {
    wYear: u16,
    wMonth: u16,
    wDayOfWeek: u16,
    wDay: u16,
    wHour: u16,
    wMinute: u16,
    wSecond: u16,
    wMilliseconds: u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lpModuleName: *const WCHAR) -> HINSTANCE;
    fn CreateMutexW(lpMutexAttributes: *const core::ffi::c_void, bInitialOwner: BOOL, lpName: *const WCHAR) -> HANDLE;
    fn GetLastError() -> DWORD;
    fn CloseHandle(hObject: HANDLE) -> BOOL;
    fn Sleep(dwMilliseconds: DWORD);
    fn GetLocalTime(lpSystemTime: *mut SYSTEMTIME);
    fn GetTickCount64() -> u64;
    fn LoadLibraryW(lpLibFileName: *const WCHAR) -> HINSTANCE;
    fn GetProcAddress(hModule: HINSTANCE, lpProcName: *const u8) -> *const core::ffi::c_void;
}

#[link(name = "user32")]
extern "system" {
    fn SetProcessDPIAware() -> BOOL;
    fn RegisterClassW(lpWndClass: *const WNDCLASSW) -> ATOM;
    fn CreateWindowExW(
        dwExStyle: DWORD,
        lpClassName: *const WCHAR,
        lpWindowName: *const WCHAR,
        dwStyle: DWORD,
        x: i32,
        y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut core::ffi::c_void,
    ) -> HWND;
    fn DefWindowProcW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    fn DestroyWindow(hWnd: HWND) -> BOOL;
    fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    fn UpdateWindow(hWnd: HWND) -> BOOL;
    fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    fn PostQuitMessage(nExitCode: i32);
    fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    fn PeekMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT, wRemoveMsg: UINT) -> BOOL;
    fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    fn RegisterHotKey(hWnd: HWND, id: i32, fsModifiers: UINT, vk: UINT) -> BOOL;
    fn UnregisterHotKey(hWnd: HWND, id: i32) -> BOOL;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(hMenu: HMENU, uFlags: UINT, uIDNewItem: usize, lpNewItem: *const WCHAR) -> BOOL;
    fn TrackPopupMenu(hMenu: HMENU, uFlags: UINT, x: i32, y: i32, nReserved: i32, hWnd: HWND, prcRect: *const RECT) -> BOOL;
    fn DestroyMenu(hMenu: HMENU) -> BOOL;
    fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const WCHAR) -> HCURSOR;
    fn SetCursor(hCursor: HCURSOR) -> HCURSOR;
    fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const WCHAR) -> HICON;
    fn CreateIconIndirect(piconinfo: *const ICONINFO) -> HICON;
    fn DestroyIcon(hIcon: HICON) -> BOOL;
    fn GetSystemMetrics(nIndex: i32) -> i32;
    fn MonitorFromPoint(pt: POINT, dwFlags: DWORD) -> HMONITOR;
    fn GetMonitorInfoW(hMonitor: HMONITOR, lpmi: *mut MONITORINFO) -> BOOL;
    fn GetDC(hWnd: HWND) -> HDC;
    fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
    fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    fn FillRect(hDC: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    fn DrawTextW(hdc: HDC, lpchText: *const WCHAR, cchText: i32, lprc: *mut RECT, format: UINT) -> i32;
    fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    fn OpenClipboard(hWndNewOwner: HWND) -> BOOL;
    fn EmptyClipboard() -> BOOL;
    fn SetClipboardData(uFormat: UINT, hMem: HANDLE) -> HANDLE;
    fn CloseClipboard() -> BOOL;
    fn SetCapture(hWnd: HWND) -> HWND;
    fn ReleaseCapture() -> BOOL;
    fn ExcludeClipRect(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn DeleteDC(hdc: HDC) -> BOOL;
    fn CreateCompatibleBitmap(hdc: HDC, cx: i32, cy: i32) -> HBITMAP;
    fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: UINT,
        ppvBits: *mut *mut core::ffi::c_void,
        hSection: HANDLE,
        offset: DWORD,
    ) -> HBITMAP;
    fn GetDIBits(
        hdc: HDC,
        hbm: HBITMAP,
        start: UINT,
        cLines: UINT,
        lpvBits: *mut core::ffi::c_void,
        lpbmi: *mut BITMAPINFO,
        usage: UINT,
    ) -> i32;
    fn CreateBitmap(nWidth: i32, nHeight: i32, nPlanes: UINT, nBitCount: UINT, lpBits: *const core::ffi::c_void) -> HBITMAP;
    fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    fn BitBlt(hdc: HDC, x: i32, y: i32, cx: i32, cy: i32, hdcSrc: HDC, x1: i32, y1: i32, rop: DWORD) -> BOOL;
    fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    fn CreatePen(iStyle: i32, cWidth: i32, color: COLORREF) -> HPEN;
    fn RoundRect(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32, width: i32, height: i32) -> BOOL;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
    fn CreateFontW(
        cHeight: i32,
        cWidth: i32,
        cEscapement: i32,
        cOrientation: i32,
        cWeight: i32,
        bItalic: DWORD,
        bUnderline: DWORD,
        bStrikeOut: DWORD,
        iCharSet: DWORD,
        iOutPrecision: DWORD,
        iClipPrecision: DWORD,
        iQuality: DWORD,
        iPitchAndFamily: DWORD,
        pszFaceName: *const WCHAR,
    ) -> HFONT;
    fn SaveDC(hdc: HDC) -> i32;
    fn RestoreDC(hdc: HDC, nSavedDC: i32) -> BOOL;
    fn GdiAlphaBlend(
        hdcDest: HDC,
        xoriginDest: i32,
        yoriginDest: i32,
        wDest: i32,
        hDest: i32,
        hdcSrc: HDC,
        xoriginSrc: i32,
        yoriginSrc: i32,
        wSrc: i32,
        hSrc: i32,
        ftn: BLENDFUNCTION,
    ) -> BOOL;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(dwMessage: DWORD, lpData: *mut NOTIFYICONDATAW) -> BOOL;
    fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const WCHAR,
        lpFile: *const WCHAR,
        lpParameters: *const WCHAR,
        lpDirectory: *const WCHAR,
        nShowCmd: i32,
    ) -> HINSTANCE;
}

type FnGdiplusStartup = unsafe extern "system" fn(*mut ULONG_PTR, *const GdiplusStartupInput, *mut core::ffi::c_void) -> i32;
type FnGdiplusShutdown = unsafe extern "system" fn(ULONG_PTR);
type FnGdipCreateBitmapFromHBITMAP = unsafe extern "system" fn(HBITMAP, HANDLE, *mut HANDLE) -> i32;
type FnGdipSaveImageToFile = unsafe extern "system" fn(HANDLE, *const WCHAR, *const GUID, *const core::ffi::c_void) -> i32;
type FnGdipDisposeImage = unsafe extern "system" fn(HANDLE) -> i32;

struct DynApis {
    gp_startup: Option<FnGdiplusStartup>,
    gp_shutdown: Option<FnGdiplusShutdown>,
    gp_from_hbitmap: Option<FnGdipCreateBitmapFromHBITMAP>,
    gp_save_file: Option<FnGdipSaveImageToFile>,
    gp_dispose: Option<FnGdipDisposeImage>,
}

unsafe fn load_dyn_apis() -> DynApis {
    let gp = LoadLibraryW(wide("gdiplus.dll").as_ptr());

    macro_rules! sym {
        ($mod:expr, $name:expr, $ty:ty) => {
            if $mod.is_null() {
                None
            } else {
                let p = GetProcAddress($mod, concat!($name, "\0").as_ptr());
                if p.is_null() { None } else { Some(std::mem::transmute::<_, $ty>(p)) }
            }
        };
    }

    DynApis {
        gp_startup: sym!(gp, "GdiplusStartup", FnGdiplusStartup),
        gp_shutdown: sym!(gp, "GdiplusShutdown", FnGdiplusShutdown),
        gp_from_hbitmap: sym!(gp, "GdipCreateBitmapFromHBITMAP", FnGdipCreateBitmapFromHBITMAP),
        gp_save_file: sym!(gp, "GdipSaveImageToFile", FnGdipSaveImageToFile),
        gp_dispose: sym!(gp, "GdipDisposeImage", FnGdipDisposeImage),
    }
}

static mut APIS: Option<DynApis> = None;

unsafe fn GdiplusStartup(token: *mut ULONG_PTR, input: *const GdiplusStartupInput, output: *mut core::ffi::c_void) -> i32 {
    if let Some(ref apis) = APIS {
        if let Some(f) = apis.gp_startup {
            return f(token, input, output);
        }
    }
    -1
}

unsafe fn GdiplusShutdown(token: ULONG_PTR) {
    if let Some(ref apis) = APIS {
        if let Some(f) = apis.gp_shutdown {
            f(token);
        }
    }
}

unsafe fn GdipCreateBitmapFromHBITMAP(hbm: HBITMAP, hpal: HANDLE, bitmap: *mut HANDLE) -> i32 {
    if let Some(ref apis) = APIS {
        if let Some(f) = apis.gp_from_hbitmap {
            return f(hbm, hpal, bitmap);
        }
    }
    -1
}

unsafe fn GdipSaveImageToFile(image: HANDLE, filename: *const WCHAR, clsid: *const GUID, params: *const core::ffi::c_void) -> i32 {
    if let Some(ref apis) = APIS {
        if let Some(f) = apis.gp_save_file {
            return f(image, filename, clsid, params);
        }
    }
    -1
}

unsafe fn GdipDisposeImage(image: HANDLE) -> i32 {
    if let Some(ref apis) = APIS {
        if let Some(f) = apis.gp_dispose {
            return f(image);
        }
    }
    -1
}

const PNG_CLSID: GUID = GUID {
    Data1: 0x557CF406,
    Data2: 0x1A04,
    Data3: 0x11D3,
    Data4: [0x9A, 0x73, 0x00, 0x00, 0xF8, 0x1E, 0xF3, 0x2E],
};

#[inline]
const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

fn wide(s: &str) -> Vec<WCHAR> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn copy_wide(dst: &mut [WCHAR], s: &str) {
    let w = wide(s);
    let n = w.len().min(dst.len());
    dst[..n].copy_from_slice(&w[..n]);
    if n < dst.len() {
        dst[n] = 0;
    } else if !dst.is_empty() {
        dst[dst.len() - 1] = 0;
    }
}

fn save_dir() -> PathBuf {
    std::env::temp_dir().join("Screenshots")
}

static CAPTURING: AtomicBool = AtomicBool::new(false);
static LAST_DONE_TICK: AtomicU64 = AtomicU64::new(0);

unsafe fn flush_hotkeys_and_finish() {
    let mut msg: MSG = zeroed();
    while PeekMessageW(&mut msg, null_mut(), WM_HOTKEY, WM_HOTKEY, PM_REMOVE) != 0 {}
    LAST_DONE_TICK.store(GetTickCount64(), Ordering::SeqCst);
    CAPTURING.store(false, Ordering::SeqCst);
}

struct AppState {
    hinstance: HINSTANCE,
    tray_hwnd: HWND,
    overlay_hwnd: HWND,
    tray_icon: HICON,
    hand_cursor: HCURSOR,
    cross_cursor: HCURSOR,
    bar_visible: bool,
    bar_hover: i32, // 0 none, 1 full, 2 region, 3 cancel
    bar_rect: RECT,
    active_mon_client: RECT,
    active_mon_screen: RECT,
    frozen_bmp: HBITMAP,
    frozen_dc: HDC,
    dim_bmp: HBITMAP,
    dim_dc: HDC,
    back_bmp: HBITMAP,
    back_dc: HDC,
    virt_rect: RECT,
    dragging: bool,
    start_pt: POINT,
    cur_pt: POINT,
    gdiplus_token: ULONG_PTR,
}

static mut APP: *mut AppState = null_mut();

unsafe fn get_app() -> &'static mut AppState {
    &mut *APP
}

unsafe fn show_balloon(title: &str, msg: &str, flags: DWORD) {
    let app = get_app();
    let mut nid: NOTIFYICONDATAW = zeroed();
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as DWORD;
    nid.hWnd = app.tray_hwnd;
    nid.uID = TRAY_ICON_ID;
    nid.uFlags = NIF_INFO;
    copy_wide(&mut nid.szInfoTitle, title);
    copy_wide(&mut nid.szInfo, msg);
    nid.dwInfoFlags = flags;
    Shell_NotifyIconW(NIM_MODIFY, &mut nid);
}

unsafe fn create_custom_tray_icon() -> HICON {
    let size = 32i32;
    let mut bmi: BITMAPINFO = zeroed();
    bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as DWORD;
    bmi.bmiHeader.biWidth = size;
    bmi.bmiHeader.biHeight = -size;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    let mut bits: *mut core::ffi::c_void = null_mut();
    let hbm_color = CreateDIBSection(null_mut(), &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if hbm_color.is_null() || bits.is_null() {
        return LoadIconW(null_mut(), IDI_APPLICATION as *const WCHAR);
    }

    let pixels = std::slice::from_raw_parts_mut(bits as *mut u32, (size * size) as usize);
    let cx = 15.5f32;
    let cy = 15.5f32;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = (y * size + x) as usize;
            pixels[idx] = if dist <= 14.5 { 0xFF1E1818 } else { 0x00000000 };
        }
    }

    let cyan: u32 = 0xFFF8BD38;
    for i in 0..6 {
        for t in 0..2 {
            pixels[((8 + t) * size + (8 + i)) as usize] = cyan;
            pixels[((8 + i) * size + (8 + t)) as usize] = cyan;
            pixels[((8 + t) * size + (23 - i)) as usize] = cyan;
            pixels[((8 + i) * size + (23 - t)) as usize] = cyan;
            pixels[((23 - t) * size + (8 + i)) as usize] = cyan;
            pixels[((23 - i) * size + (8 + t)) as usize] = cyan;
            pixels[((23 - t) * size + (23 - i)) as usize] = cyan;
            pixels[((23 - i) * size + (23 - t)) as usize] = cyan;
        }
    }
    for y in 14..18 {
        for x in 14..18 {
            pixels[(y * size + x) as usize] = 0xFFFFFFFF;
        }
    }

    let mask_bytes = [0u8; 32 * 4];
    let hbm_mask = CreateBitmap(size, size, 1, 1, mask_bytes.as_ptr() as *const _);
    let ii = ICONINFO {
        fIcon: 1,
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: hbm_mask,
        hbmColor: hbm_color,
    };
    let icon = CreateIconIndirect(&ii);
    DeleteObject(hbm_color);
    DeleteObject(hbm_mask);
    if icon.is_null() {
        LoadIconW(null_mut(), IDI_APPLICATION as *const WCHAR)
    } else {
        icon
    }
}

unsafe fn save_and_copy_hbitmap(src_dc: HDC, src_x: i32, src_y: i32, w: i32, h: i32, label: &str, need_pixels: bool) -> Vec<u32> {
    let dir = save_dir();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        show_balloon("QuickSnap Error", &e.to_string(), NIIF_ERROR);
        return Vec::new();
    }

    let screen_dc = GetDC(null_mut());
    let mem_dc = CreateCompatibleDC(screen_dc);
    let hbmp = CreateCompatibleBitmap(screen_dc, w, h);
    let old = SelectObject(mem_dc, hbmp);
    BitBlt(mem_dc, 0, 0, w, h, src_dc, src_x, src_y, SRCCOPY);
    SelectObject(mem_dc, old);

    let mut orig_pixels = Vec::new();
    if need_pixels {
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as DWORD;
        bmi.bmiHeader.biWidth = w;
        bmi.bmiHeader.biHeight = -h; // top-down
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;
        orig_pixels = vec![0u32; (w as usize) * (h as usize)];
        if GetDIBits(
            mem_dc,
            hbmp,
            0,
            h as UINT,
            orig_pixels.as_mut_ptr() as *mut _,
            &mut bmi,
            DIB_RGB_COLORS,
        ) == 0
        {
            orig_pixels.clear();
        }
    }

    let mut st: SYSTEMTIME = zeroed();
    GetLocalTime(&mut st);
    let fname = format!(
        "Screenshot_{:04}{:02}{:02}_{:02}{:02}{:02}_{:03}.png",
        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond, st.wMilliseconds
    );
    let full_path = dir.join(fname);
    let wpath = wide(&full_path.to_string_lossy());

    let mut gp_bmp: HANDLE = null_mut();
    let save_ok = GdipCreateBitmapFromHBITMAP(hbmp, null_mut(), &mut gp_bmp) == ERROR_SUCCESS_GDIPLUS
        && !gp_bmp.is_null()
        && GdipSaveImageToFile(gp_bmp, wpath.as_ptr(), &PNG_CLSID, null()) == ERROR_SUCCESS_GDIPLUS;
    if !gp_bmp.is_null() {
        GdipDisposeImage(gp_bmp);
    }

    let mut clip_ok = false;
    if OpenClipboard(get_app().tray_hwnd) != 0 {
        EmptyClipboard();
        if !SetClipboardData(CF_BITMAP, hbmp).is_null() {
            clip_ok = true;
        }
        CloseClipboard();
    }
    if !clip_ok {
        DeleteObject(hbmp);
    }

    DeleteDC(mem_dc);
    ReleaseDC(null_mut(), screen_dc);

    if save_ok {
        let msg = format!("{} (copied & saved to temp)", label);
        show_balloon("QuickSnap", &msg, NIIF_NONE);
    } else {
        show_balloon("QuickSnap Error", "Could not save PNG file.", NIIF_ERROR);
    }
    orig_pixels
}

unsafe fn open_save_dir() {
    let dir = save_dir();
    let _ = std::fs::create_dir_all(&dir);
    let op = wide("open");
    let exe = wide("explorer.exe");
    let arg = wide(&dir.to_string_lossy());
    ShellExecuteW(null_mut(), op.as_ptr(), exe.as_ptr(), arg.as_ptr(), null(), SW_SHOW);
}

unsafe fn open_keyboard_settings() {
    let op = wide("open");
    let uri = wide("ms-settings:easeofaccess-keyboard");
    ShellExecuteW(null_mut(), op.as_ptr(), uri.as_ptr(), null(), null(), SW_SHOW);
}

static mut RIPPLE_DC: HDC = null_mut();
static mut RIPPLE_W: i32 = 0;
static mut RIPPLE_H: i32 = 0;

#[inline(always)]
fn sample_bilinear_fast(src: &[u32], w: usize, h: usize, sx: f32, sy: f32) -> (i32, i32, i32) {
    let sx = sx.clamp(0.0, (w - 1) as f32);
    let sy = sy.clamp(0.0, (h - 1) as f32);
    let x0 = sx as usize;
    let y0 = sy as usize;
    let x1 = if x0 + 1 < w { x0 + 1 } else { x0 };
    let y1 = if y0 + 1 < h { y0 + 1 } else { y0 };

    let fx = ((sx - x0 as f32) * 256.0) as i32;
    let fy = ((sy - y0 as f32) * 256.0) as i32;
    let ifx = 256 - fx;
    let ify = 256 - fy;

    let w00 = (ifx * ify) >> 8;
    let w10 = (fx * ify) >> 8;
    let w01 = (ifx * fy) >> 8;
    let w11 = 256 - w00 - w10 - w01;

    let row0 = y0 * w;
    let row1 = y1 * w;
    let p00 = src[row0 + x0];
    let p10 = src[row0 + x1];
    let p01 = src[row1 + x0];
    let p11 = src[row1 + x1];

    let b = ((p00 & 0xFF) as i32 * w00
        + (p10 & 0xFF) as i32 * w10
        + (p01 & 0xFF) as i32 * w01
        + (p11 & 0xFF) as i32 * w11)
        >> 8;
    let g = (((p00 >> 8) & 0xFF) as i32 * w00
        + ((p10 >> 8) & 0xFF) as i32 * w10
        + ((p01 >> 8) & 0xFF) as i32 * w01
        + ((p11 >> 8) & 0xFF) as i32 * w11)
        >> 8;
    let r = (((p00 >> 16) & 0xFF) as i32 * w00
        + ((p10 >> 16) & 0xFF) as i32 * w10
        + ((p01 >> 16) & 0xFF) as i32 * w01
        + ((p11 >> 16) & 0xFF) as i32 * w11)
        >> 8;
    (b, g, r)
}

unsafe fn show_ripple(x: i32, y: i32, w: i32, h: i32, orig: &[u32]) {
    if w < 16 || h < 16 || orig.len() != (w as usize) * (h as usize) {
        return;
    }

    let app = get_app();
    let screen_dc = GetDC(null_mut());
    let mem_dc = CreateCompatibleDC(screen_dc);

    let mut bmi: BITMAPINFO = zeroed();
    bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as DWORD;
    bmi.bmiHeader.biWidth = w;
    bmi.bmiHeader.biHeight = -h;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    let mut bits: *mut core::ffi::c_void = null_mut();
    let dib = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if dib.is_null() || bits.is_null() {
        DeleteDC(mem_dc);
        ReleaseDC(null_mut(), screen_dc);
        return;
    }
    let old_obj = SelectObject(mem_dc, dib);
    let dst = std::slice::from_raw_parts_mut(bits as *mut u32, orig.len());
    dst.copy_from_slice(orig);

    RIPPLE_DC = mem_dc;
    RIPPLE_W = w;
    RIPPLE_H = h;

    let cls = wide("QuickSnapFlashClass");
    let hwnd = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
        cls.as_ptr(),
        wide("QuickSnapRipple").as_ptr(),
        WS_POPUP | WS_VISIBLE,
        x,
        y,
        w,
        h,
        null_mut(),
        null_mut(),
        app.hinstance,
        null_mut(),
    );
    if hwnd.is_null() {
        RIPPLE_DC = null_mut();
        SelectObject(mem_dc, old_obj);
        DeleteObject(dib);
        DeleteDC(mem_dc);
        ReleaseDC(null_mut(), screen_dc);
        return;
    }

    // Long, gentle single rolling wave LUT (no per-pixel sin/cos, no thread spawn stutter)
    let mut lut_disp = [0.0f32; 257];
    let mut lut_slope = [0.0f32; 257];
    for i in 0..=256 {
        let u = ((i as f32) / 128.0 - 1.0) * std::f32::consts::PI;
        let c = 0.5 * (1.0 + u.cos());
        let env = c * c;
        let phase = u * 1.0;
        lut_disp[i] = phase.sin() * env;
        lut_slope[i] = phase.cos() * env;
    }

    let wu = w as usize;
    let hu = h as usize;
    let cx = (w as f32) * 0.5;
    let cy = (h as f32) * 0.5;
    let max_r = (cx * cx + cy * cy).sqrt() * 1.08;
    let min_dim = (w.min(h) as f32).max(64.0);
    // Longer wavelength + softer amplitude ("giảm bụng sóng, tăng độ dài sóng")
    let band = (min_dim * 0.28).clamp(90.0, 300.0);
    let max_disp = (min_dim * 0.008).clamp(3.0, 9.0);
    let lut_scale = 128.0 / band;

    let frames = 20;
    let wnd_dc = GetDC(hwnd);

    let mut has_prev = false;
    let mut prev_min_x = 0usize;
    let mut prev_max_x = 0usize;
    let mut prev_min_y = 0usize;
    let mut prev_max_y = 0usize;

    for f in 0..frames {
        let t0 = std::time::Instant::now();
        let p = (f as f32) / ((frames - 1) as f32);
        let ease = 1.0 - (1.0 - p).powi(2);
        let wave_r = ease * max_r;
        let attack = (p / 0.14).min(1.0);
        let decay = (1.0 - p).powf(1.25);
        let strength = max_disp * attack * decay;
        let sheen_amp = 11.0 * attack * decay;

        if has_prev {
            for py in prev_min_y..=prev_max_y {
                let row = py * wu;
                dst[row + prev_min_x..=row + prev_max_x]
                    .copy_from_slice(&orig[row + prev_min_x..=row + prev_max_x]);
            }
        }

        let inner_r = (wave_r - band).max(0.0);
        let outer_r = wave_r + band;
        let inner_r2 = inner_r * inner_r;
        let outer_r2 = outer_r * outer_r;

        let min_x = ((cx - outer_r).floor() as i32).max(0) as usize;
        let max_x = ((cx + outer_r).ceil() as i32).min(w - 1) as usize;
        let min_y = ((cy - outer_r).floor() as i32).max(0) as usize;
        let max_y = ((cy + outer_r).ceil() as i32).min(h - 1) as usize;

        // 2×2 block wave evaluation on main thread: 4× fewer sqrt/div/LUT ops, 0 thread-spawn jitter
        let mut py = min_y;
        while py <= max_y {
            let py_f = py as f32 + 0.5;
            let dy = py_f - cy;
            let dy2 = dy * dy;
            let has_row1 = py + 1 <= max_y;
            let row0 = py * wu;
            let row1 = (py + 1) * wu;

            let mut px = min_x;
            while px <= max_x {
                let px_f = px as f32 + 0.5;
                let dx = px_f - cx;
                let d2 = dx * dx + dy2;
                if d2 >= inner_r2 && d2 <= outer_r2 && d2 >= 1.0 {
                    let d = d2.sqrt();
                    let lut_f = (d - wave_r) * lut_scale + 128.0;
                    let idx = if lut_f <= 0.0 {
                        0
                    } else if lut_f >= 256.0 {
                        256
                    } else {
                        lut_f as usize
                    };

                    let disp = lut_disp[idx] * strength;
                    let slope = lut_slope[idx];
                    let inv_d = 1.0 / d;
                    let ux = dx * inv_d;
                    let uy = dy * inv_d;
                    let ox = ux * disp;
                    let oy = uy * disp;
                    let light = ((ux * -0.707 + uy * -0.707) * slope * sheen_amp) as i32;
                    let light_b = light + (light / 8);

                    let has_col1 = px + 1 <= max_x;

                    let (mut b, mut g, mut r) = sample_bilinear_fast(orig, wu, hu, px as f32 - ox, py as f32 - oy);
                    r = (r + light).clamp(0, 255);
                    g = (g + light).clamp(0, 255);
                    b = (b + light_b).clamp(0, 255);
                    dst[row0 + px] = 0xFF000000 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);

                    if has_col1 {
                        let (mut b, mut g, mut r) =
                            sample_bilinear_fast(orig, wu, hu, (px + 1) as f32 - ox, py as f32 - oy);
                        r = (r + light).clamp(0, 255);
                        g = (g + light).clamp(0, 255);
                        b = (b + light_b).clamp(0, 255);
                        dst[row0 + px + 1] = 0xFF000000 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);
                    }
                    if has_row1 {
                        let (mut b, mut g, mut r) =
                            sample_bilinear_fast(orig, wu, hu, px as f32 - ox, (py + 1) as f32 - oy);
                        r = (r + light).clamp(0, 255);
                        g = (g + light).clamp(0, 255);
                        b = (b + light_b).clamp(0, 255);
                        dst[row1 + px] = 0xFF000000 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);

                        if has_col1 {
                            let (mut b, mut g, mut r) =
                                sample_bilinear_fast(orig, wu, hu, (px + 1) as f32 - ox, (py + 1) as f32 - oy);
                            r = (r + light).clamp(0, 255);
                            g = (g + light).clamp(0, 255);
                            b = (b + light_b).clamp(0, 255);
                            dst[row1 + px + 1] = 0xFF000000 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);
                        }
                    }
                }
                px += 2;
            }
            py += 2;
        }

        let (bx0, by0, bx1, by1) = if has_prev {
            (
                prev_min_x.min(min_x),
                prev_min_y.min(min_y),
                prev_max_x.max(max_x),
                prev_max_y.max(max_y),
            )
        } else {
            (min_x, min_y, max_x, max_y)
        };
        BitBlt(
            wnd_dc,
            bx0 as i32,
            by0 as i32,
            (bx1 - bx0 + 1) as i32,
            (by1 - by0 + 1) as i32,
            mem_dc,
            bx0 as i32,
            by0 as i32,
            SRCCOPY,
        );

        has_prev = true;
        prev_min_x = min_x;
        prev_max_x = max_x;
        prev_min_y = min_y;
        prev_max_y = max_y;

        let elapsed = t0.elapsed().as_millis() as i32;
        let wait = 16 - elapsed;
        if wait > 0 {
            Sleep(wait as DWORD);
        }
    }

    ReleaseDC(hwnd, wnd_dc);
    DestroyWindow(hwnd);
    RIPPLE_DC = null_mut();
    SelectObject(mem_dc, old_obj);
    DeleteObject(dib);
    DeleteDC(mem_dc);
    ReleaseDC(null_mut(), screen_dc);
}

unsafe extern "system" fn flash_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !RIPPLE_DC.is_null() {
                BitBlt(hdc, 0, 0, RIPPLE_W, RIPPLE_H, RIPPLE_DC, 0, 0, SRCCOPY);
            }
            EndPaint(hwnd, &ps);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn cleanup_overlay_bitmaps() {
    let app = get_app();
    if !app.back_dc.is_null() {
        DeleteDC(app.back_dc);
        app.back_dc = null_mut();
    }
    if !app.back_bmp.is_null() {
        DeleteObject(app.back_bmp);
        app.back_bmp = null_mut();
    }
    if !app.dim_dc.is_null() {
        DeleteDC(app.dim_dc);
        app.dim_dc = null_mut();
    }
    if !app.dim_bmp.is_null() {
        DeleteObject(app.dim_bmp);
        app.dim_bmp = null_mut();
    }
    if !app.frozen_dc.is_null() {
        DeleteDC(app.frozen_dc);
        app.frozen_dc = null_mut();
    }
    if !app.frozen_bmp.is_null() {
        DeleteObject(app.frozen_bmp);
        app.frozen_bmp = null_mut();
    }
}

unsafe fn capture_fullscreen() {
    if CAPTURING.swap(true, Ordering::SeqCst) {
        return;
    }

    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as DWORD;
    GetMonitorInfoW(mon, &mut mi);

    let w = mi.rcMonitor.right - mi.rcMonitor.left;
    let h = mi.rcMonitor.bottom - mi.rcMonitor.top;
    let screen_dc = GetDC(null_mut());
    let orig = save_and_copy_hbitmap(screen_dc, mi.rcMonitor.left, mi.rcMonitor.top, w, h, "Captured full screen", true);
    ReleaseDC(null_mut(), screen_dc);

    show_ripple(mi.rcMonitor.left, mi.rcMonitor.top, w, h, &orig);
    flush_hotkeys_and_finish();
}

unsafe fn start_capture_overlay(show_bar: bool) {
    if CAPTURING.swap(true, Ordering::SeqCst) {
        return;
    }

    let app = get_app();
    cleanup_overlay_bitmaps();

    let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
    let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
    let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
    let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
    app.virt_rect = RECT { left: vx, top: vy, right: vx + vw, bottom: vy + vh };

    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as DWORD;
    GetMonitorInfoW(mon, &mut mi);

    app.active_mon_screen = mi.rcMonitor;
    app.active_mon_client = RECT {
        left: mi.rcMonitor.left - vx,
        top: mi.rcMonitor.top - vy,
        right: mi.rcMonitor.right - vx,
        bottom: mi.rcMonitor.bottom - vy,
    };

    let bx = (mi.rcWork.left - vx) + (mi.rcWork.right - mi.rcWork.left - BAR_W) / 2;
    let by = (mi.rcWork.top - vy) + 28;
    app.bar_rect = RECT { left: bx, top: by, right: bx + BAR_W, bottom: by + BAR_H };

    let screen_dc = GetDC(null_mut());
    app.frozen_dc = CreateCompatibleDC(screen_dc);
    app.frozen_bmp = CreateCompatibleBitmap(screen_dc, vw, vh);
    SelectObject(app.frozen_dc, app.frozen_bmp);
    BitBlt(app.frozen_dc, 0, 0, vw, vh, screen_dc, vx, vy, SRCCOPY);

    // Darkened shadow copy over the frozen screen
    app.dim_dc = CreateCompatibleDC(screen_dc);
    app.dim_bmp = CreateCompatibleBitmap(screen_dc, vw, vh);
    SelectObject(app.dim_dc, app.dim_bmp);
    let black = CreateSolidBrush(rgb(0, 0, 0));
    let rc_all = RECT { left: 0, top: 0, right: vw, bottom: vh };
    FillRect(app.dim_dc, &rc_all, black);
    DeleteObject(black);
    let bf = BLENDFUNCTION { BlendOp: AC_SRC_OVER, BlendFlags: 0, SourceConstantAlpha: 130, AlphaFormat: 0 };
    GdiAlphaBlend(app.dim_dc, 0, 0, vw, vh, app.frozen_dc, 0, 0, vw, vh, bf);

    // Backbuffer for flicker-free painting of overlay + floating bar
    app.back_dc = CreateCompatibleDC(screen_dc);
    app.back_bmp = CreateCompatibleBitmap(screen_dc, vw, vh);
    SelectObject(app.back_dc, app.back_bmp);
    ReleaseDC(null_mut(), screen_dc);

    app.bar_visible = show_bar;
    app.bar_hover = 0;
    app.dragging = false;

    let cls = wide("QuickSnapOverlayClass");
    let title = wide("QuickSnapOverlay");
    app.overlay_hwnd = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
        cls.as_ptr(),
        title.as_ptr(),
        WS_POPUP | WS_VISIBLE,
        vx,
        vy,
        vw,
        vh,
        app.tray_hwnd,
        null_mut(),
        app.hinstance,
        null_mut(),
    );
    SetForegroundWindow(app.overlay_hwnd);
    UpdateWindow(app.overlay_hwnd);
}

fn hit_bar(bar: RECT, x: i32, y: i32) -> i32 {
    let lx = x - bar.left;
    let ly = y - bar.top;
    if lx < 0 || lx > BAR_W || ly < 10 || ly > 46 {
        return 0;
    }
    if lx >= 10 && lx <= 146 {
        return 1; // Full screen
    }
    if lx >= 156 && lx <= 292 {
        return 2; // Region
    }
    if lx >= 302 && lx <= 362 {
        return 3; // Cancel
    }
    0
}

unsafe fn draw_bar_button(hdc: HDC, r: RECT, text: &str, bg_color: COLORREF, font: HFONT) {
    let br = CreateSolidBrush(bg_color);
    let pen = CreatePen(PS_SOLID, 1, bg_color);
    let old_b = SelectObject(hdc, br);
    let old_p = SelectObject(hdc, pen);
    RoundRect(hdc, r.left, r.top, r.right, r.bottom, 8, 8);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    DeleteObject(br);
    DeleteObject(pen);

    SetBkMode(hdc, TRANSPARENT_BK);
    SetTextColor(hdc, rgb(255, 255, 255));
    let old_f = SelectObject(hdc, font);
    let wt = wide(text);
    let mut tr = r;
    DrawTextW(hdc, wt.as_ptr(), (wt.len() - 1) as i32, &mut tr, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    SelectObject(hdc, old_f);
}

unsafe fn draw_floating_bar(hdc: HDC, bar: RECT, hover: i32) {
    let bg = CreateSolidBrush(rgb(28, 28, 34));
    let border = CreatePen(PS_SOLID, 1, rgb(76, 76, 92));
    let old_b = SelectObject(hdc, bg);
    let old_p = SelectObject(hdc, border);
    RoundRect(hdc, bar.left, bar.top, bar.right, bar.bottom, 14, 14);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    DeleteObject(bg);
    DeleteObject(border);

    let font_name = wide("Segoe UI");
    let font = CreateFontW(-14, 0, 0, 0, 500, 0, 0, 0, 1, 0, 0, 5, 0, font_name.as_ptr());

    let c1 = if hover == 1 { rgb(66, 66, 80) } else { rgb(46, 46, 56) };
    let c2 = if hover == 2 { rgb(14, 165, 233) } else { rgb(2, 132, 199) };
    let c3 = if hover == 3 { rgb(220, 38, 38) } else { rgb(52, 52, 62) };

    draw_bar_button(
        hdc,
        RECT { left: bar.left + 10, top: bar.top + 10, right: bar.left + 146, bottom: bar.top + 46 },
        "Toàn màn hình",
        c1,
        font,
    );
    draw_bar_button(
        hdc,
        RECT { left: bar.left + 156, top: bar.top + 10, right: bar.left + 292, bottom: bar.top + 46 },
        "Khu vực",
        c2,
        font,
    );
    draw_bar_button(
        hdc,
        RECT { left: bar.left + 302, top: bar.top + 10, right: bar.left + 362, bottom: bar.top + 46 },
        "✕",
        c3,
        font,
    );
    DeleteObject(font);
}

unsafe fn finish_overlay_fullscreen(hwnd: HWND) {
    let app = get_app();
    let mc = app.active_mon_client;
    let ms = app.active_mon_screen;
    let w = mc.right - mc.left;
    let h = mc.bottom - mc.top;

    ShowWindow(hwnd, SW_HIDE);
    let orig = save_and_copy_hbitmap(app.frozen_dc, mc.left, mc.top, w, h, "Captured full screen", true);
    DestroyWindow(hwnd);
    app.overlay_hwnd = null_mut();
    app.bar_visible = false;
    app.bar_hover = 0;
    app.dragging = false;
    cleanup_overlay_bitmaps();

    show_ripple(ms.left, ms.top, w, h, &orig);
    flush_hotkeys_and_finish();
}

unsafe fn cancel_overlay(hwnd: HWND) {
    let app = get_app();
    if app.dragging {
        app.dragging = false;
        ReleaseCapture();
    }
    DestroyWindow(hwnd);
    app.overlay_hwnd = null_mut();
    app.bar_visible = false;
    app.bar_hover = 0;
    cleanup_overlay_bitmaps();
    flush_hotkeys_and_finish();
}

fn norm_rect(a: POINT, b: POINT) -> RECT {
    RECT {
        left: a.x.min(b.x),
        top: a.y.min(b.y),
        right: a.x.max(b.x),
        bottom: a.y.max(b.y),
    }
}

unsafe extern "system" fn overlay_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_SETCURSOR => {
            let app = get_app();
            let mut pt: POINT = zeroed();
            GetCursorPos(&mut pt);
            let cx = pt.x - app.virt_rect.left;
            let cy = pt.y - app.virt_rect.top;
            if app.bar_visible && hit_bar(app.bar_rect, cx, cy) != 0 {
                SetCursor(app.hand_cursor);
            } else {
                SetCursor(app.cross_cursor);
            }
            1
        }
        WM_PAINT => {
            let app = get_app();
            let mut ps: PAINTSTRUCT = zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let vw = app.virt_rect.right - app.virt_rect.left;
            let vh = app.virt_rect.bottom - app.virt_rect.top;
            let bdc = app.back_dc;

            if app.dragging {
                let r = norm_rect(app.start_pt, app.cur_pt);
                let rw = r.right - r.left;
                let rh = r.bottom - r.top;

                let saved = SaveDC(bdc);
                ExcludeClipRect(bdc, r.left, r.top, r.right, r.bottom);
                BitBlt(bdc, 0, 0, vw, vh, app.dim_dc, 0, 0, SRCCOPY);
                RestoreDC(bdc, saved);

                if rw > 0 && rh > 0 {
                    BitBlt(bdc, r.left, r.top, rw, rh, app.frozen_dc, r.left, r.top, SRCCOPY);
                }

                let cyan = CreateSolidBrush(rgb(56, 189, 248));
                let b1 = RECT { left: r.left, top: r.top, right: r.right, bottom: r.top + 2 };
                let b2 = RECT { left: r.left, top: r.bottom - 2, right: r.right, bottom: r.bottom };
                let b3 = RECT { left: r.left, top: r.top, right: r.left + 2, bottom: r.bottom };
                let b4 = RECT { left: r.right - 2, top: r.top, right: r.right, bottom: r.bottom };
                FillRect(bdc, &b1, cyan);
                FillRect(bdc, &b2, cyan);
                FillRect(bdc, &b3, cyan);
                FillRect(bdc, &b4, cyan);
                DeleteObject(cyan);

                let text = format!("{} × {}", rw, rh);
                let bw = 96;
                let bh = 24;
                let bx = r.left;
                let by = if r.top - bh - 6 >= 4 { r.top - bh - 6 } else { r.bottom + 6 };
                let badge = RECT { left: bx, top: by, right: bx + bw, bottom: by + bh };
                let badge_bg = CreateSolidBrush(rgb(24, 24, 30));
                FillRect(bdc, &badge, badge_bg);
                DeleteObject(badge_bg);

                let font_name = wide("Segoe UI");
                let font = CreateFontW(-13, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, font_name.as_ptr());
                SetBkMode(bdc, TRANSPARENT_BK);
                SetTextColor(bdc, rgb(255, 255, 255));
                let old_f = SelectObject(bdc, font);
                let wt = wide(&text);
                let mut tr = badge;
                DrawTextW(bdc, wt.as_ptr(), (wt.len() - 1) as i32, &mut tr, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                SelectObject(bdc, old_f);
                DeleteObject(font);
            } else {
                BitBlt(bdc, 0, 0, vw, vh, app.dim_dc, 0, 0, SRCCOPY);
                if app.bar_visible {
                    draw_floating_bar(bdc, app.bar_rect, app.bar_hover);
                }
            }

            BitBlt(hdc, 0, 0, vw, vh, bdc, 0, 0, SRCCOPY);
            EndPaint(hwnd, &ps);
            0
        }
        WM_LBUTTONDOWN => {
            let app = get_app();
            let pt = POINT { x: (lparam & 0xFFFF) as i16 as i32, y: ((lparam >> 16) & 0xFFFF) as i16 as i32 };
            if app.bar_visible {
                match hit_bar(app.bar_rect, pt.x, pt.y) {
                    1 => {
                        finish_overlay_fullscreen(hwnd);
                        return 0;
                    }
                    2 => {
                        app.bar_visible = false;
                        app.bar_hover = 0;
                        InvalidateRect(hwnd, null(), 0);
                        return 0;
                    }
                    3 => {
                        cancel_overlay(hwnd);
                        return 0;
                    }
                    _ => {
                        // Clicking anywhere outside the bar immediately defaults to Region drag
                        app.bar_visible = false;
                        app.bar_hover = 0;
                        app.dragging = true;
                        app.start_pt = pt;
                        app.cur_pt = pt;
                        SetCapture(hwnd);
                        InvalidateRect(hwnd, null(), 0);
                        return 0;
                    }
                }
            }

            app.dragging = true;
            app.start_pt = pt;
            app.cur_pt = pt;
            SetCapture(hwnd);
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_MOUSEMOVE => {
            let app = get_app();
            let pt = POINT { x: (lparam & 0xFFFF) as i16 as i32, y: ((lparam >> 16) & 0xFFFF) as i16 as i32 };
            if app.dragging {
                app.cur_pt = pt;
                InvalidateRect(hwnd, null(), 0);
            } else if app.bar_visible {
                let h = hit_bar(app.bar_rect, pt.x, pt.y);
                if h != app.bar_hover {
                    app.bar_hover = h;
                    InvalidateRect(hwnd, &app.bar_rect, 0);
                }
            }
            0
        }
        WM_LBUTTONUP => {
            let app = get_app();
            if app.dragging {
                app.dragging = false;
                ReleaseCapture();
                app.cur_pt = POINT { x: (lparam & 0xFFFF) as i16 as i32, y: ((lparam >> 16) & 0xFFFF) as i16 as i32 };
                let r = norm_rect(app.start_pt, app.cur_pt);
                let rw = r.right - r.left;
                let rh = r.bottom - r.top;

                ShowWindow(hwnd, SW_HIDE);
                if rw >= 4 && rh >= 4 {
                    let lbl = format!("Captured region {}×{}", rw, rh);
                    // No ripple effect on Region capture
                    let _ = save_and_copy_hbitmap(app.frozen_dc, r.left, r.top, rw, rh, &lbl, false);
                }
                DestroyWindow(hwnd);
                app.overlay_hwnd = null_mut();
                app.bar_visible = false;
                app.bar_hover = 0;
                cleanup_overlay_bitmaps();
                flush_hotkeys_and_finish();
            }
            0
        }
        WM_RBUTTONDOWN | WM_RBUTTONUP => {
            cancel_overlay(hwnd);
            0
        }
        WM_KEYDOWN => {
            let app = get_app();
            if wparam == VK_ESCAPE {
                cancel_overlay(hwnd);
            } else if !app.dragging && (wparam == VK_1 || wparam == VK_NUMPAD1) {
                finish_overlay_fullscreen(hwnd);
            } else if app.bar_visible
                && !app.dragging
                && (wparam == VK_2 || wparam == VK_NUMPAD2 || wparam == VK_RETURN)
            {
                app.bar_visible = false;
                app.bar_hover = 0;
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn show_tray_menu() {
    let app = get_app();
    let menu = CreatePopupMenu();
    let t_full = wide("Chụp toàn màn hình");
    let t_reg = wide("Chụp khu vực");
    let t_open = wide("Mở thư mục ảnh tạm");
    let t_set = wide("Cài đặt phím PrtSc của Windows");
    let t_exit = wide("Thoát");

    AppendMenuW(menu, MF_STRING, IDM_FULLSCREEN, t_full.as_ptr());
    AppendMenuW(menu, MF_STRING, IDM_REGION, t_reg.as_ptr());
    AppendMenuW(menu, MF_STRING, IDM_OPEN_DIR, t_open.as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    AppendMenuW(menu, MF_STRING, IDM_SETTINGS, t_set.as_ptr());
    AppendMenuW(menu, MF_STRING, IDM_EXIT, t_exit.as_ptr());

    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    SetForegroundWindow(app.tray_hwnd);
    TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, pt.x, pt.y, 0, app.tray_hwnd, null());
    DestroyMenu(menu);
}

unsafe extern "system" fn tray_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_HOTKEY => {
            let app = get_app();
            if CAPTURING.load(Ordering::SeqCst)
                || !app.overlay_hwnd.is_null()
                || GetTickCount64().saturating_sub(LAST_DONE_TICK.load(Ordering::SeqCst)) < 200
            {
                return 0;
            }
            if wparam as i32 == HOTKEY_ID {
                start_capture_overlay(true);
            } else if wparam as i32 == HOTKEY_ID_QUICK_FULL {
                capture_fullscreen();
            }
            0
        }
        WM_TRAYICON => {
            let ev = (lparam & 0xFFFF) as UINT;
            if ev == WM_RBUTTONUP {
                show_tray_menu();
            } else if ev == WM_LBUTTONDBLCLK {
                start_capture_overlay(true);
            }
            0
        }
        WM_COMMAND => {
            match wparam & 0xFFFF {
                IDM_FULLSCREEN => capture_fullscreen(),
                IDM_REGION => start_capture_overlay(false),
                IDM_OPEN_DIR => open_save_dir(),
                IDM_SETTINGS => open_keyboard_settings(),
                IDM_EXIT => {
                    DestroyWindow(hwnd);
                }
                _ => {}
            }
            0
        }
        WM_DESTROY => {
            let app = get_app();
            UnregisterHotKey(hwnd, HOTKEY_ID);
            UnregisterHotKey(hwnd, HOTKEY_ID_QUICK_FULL);
            let mut nid: NOTIFYICONDATAW = zeroed();
            nid.cbSize = size_of::<NOTIFYICONDATAW>() as DWORD;
            nid.hWnd = hwnd;
            nid.uID = TRAY_ICON_ID;
            Shell_NotifyIconW(NIM_DELETE, &mut nid);
            if !app.overlay_hwnd.is_null() {
                DestroyWindow(app.overlay_hwnd);
                app.overlay_hwnd = null_mut();
            }
            cleanup_overlay_bitmaps();
            if !app.tray_icon.is_null() {
                DestroyIcon(app.tray_icon);
                app.tray_icon = null_mut();
            }
            if app.gdiplus_token != 0 {
                GdiplusShutdown(app.gdiplus_token);
                app.gdiplus_token = 0;
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    unsafe {
        let mutex_name = wide("QuickSnap_SingleInstance_Mutex");
        let mutex = CreateMutexW(null(), 1, mutex_name.as_ptr());
        if mutex.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
            if !mutex.is_null() {
                CloseHandle(mutex);
            }
            return;
        }

        SetProcessDPIAware();
        APIS = Some(load_dyn_apis());

        let mut gp_token: ULONG_PTR = 0;
        let gp_in = GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: null(),
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        if GdiplusStartup(&mut gp_token, &gp_in, null_mut()) != ERROR_SUCCESS_GDIPLUS {
            CloseHandle(mutex);
            return;
        }

        let hinstance = GetModuleHandleW(null());

        let tray_cls = wide("QuickSnapTrayClass");
        let wc_tray = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(tray_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW as *const WCHAR),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: tray_cls.as_ptr(),
        };
        RegisterClassW(&wc_tray);

        let ov_cls = wide("QuickSnapOverlayClass");
        let wc_ov = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(overlay_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), IDC_CROSS as *const WCHAR),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: ov_cls.as_ptr(),
        };
        RegisterClassW(&wc_ov);

        let flash_cls = wide("QuickSnapFlashClass");
        let wc_flash = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(flash_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: flash_cls.as_ptr(),
        };
        RegisterClassW(&wc_flash);

        let tray_hwnd = CreateWindowExW(
            0,
            tray_cls.as_ptr(),
            wide("QuickSnap").as_ptr(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            hinstance,
            null_mut(),
        );

        let tray_icon = create_custom_tray_icon();
        let hand_cursor = LoadCursorW(null_mut(), IDC_HAND as *const WCHAR);
        let cross_cursor = LoadCursorW(null_mut(), IDC_CROSS as *const WCHAR);

        let state = Box::new(AppState {
            hinstance,
            tray_hwnd,
            overlay_hwnd: null_mut(),
            tray_icon,
            hand_cursor,
            cross_cursor,
            bar_visible: false,
            bar_hover: 0,
            bar_rect: zeroed(),
            active_mon_client: zeroed(),
            active_mon_screen: zeroed(),
            frozen_bmp: null_mut(),
            frozen_dc: null_mut(),
            dim_bmp: null_mut(),
            dim_dc: null_mut(),
            back_bmp: null_mut(),
            back_dc: null_mut(),
            virt_rect: zeroed(),
            dragging: false,
            start_pt: zeroed(),
            cur_pt: zeroed(),
            gdiplus_token: gp_token,
        });
        APP = Box::into_raw(state);

        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as DWORD;
        nid.hWnd = tray_hwnd;
        nid.uID = TRAY_ICON_ID;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAYICON;
        nid.hIcon = tray_icon;
        copy_wide(&mut nid.szTip, "QuickSnap (PrtSc: menu | Shift+PrtSc: full)");
        Shell_NotifyIconW(NIM_ADD, &mut nid);

        let hk1 = RegisterHotKey(tray_hwnd, HOTKEY_ID, MOD_NOREPEAT, VK_SNAPSHOT);
        let hk2 = RegisterHotKey(tray_hwnd, HOTKEY_ID_QUICK_FULL, MOD_SHIFT | MOD_NOREPEAT, VK_SNAPSHOT);
        if hk1 == 0 || hk2 == 0 {
            show_balloon(
                "QuickSnap - PrtSc busy",
                "Turn off 'Use the Print screen key to open screen capture' in Settings > Accessibility > Keyboard, then restart QuickSnap.",
                NIIF_WARNING,
            );
        }

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        drop(Box::from_raw(APP));
        APP = null_mut();
        CloseHandle(mutex);
    }
}
