// C Drive Cleaner - Tray Icon Edition
// No external crates: talks to Win32 (shell32/user32) directly through FFI.
// Build: rustc --edition 2021 -O -o cdrive_cleaner_tray.exe src/tray.rs

#![windows_subsystem = "windows"]

use std::ffi::c_void;
use std::process::Command;
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};

// ---------------------------------------------------------------- win32 types

type HWND = *mut c_void;
type HICON = *mut c_void;
type HCURSOR = *mut c_void;
type HBRUSH = *mut c_void;
type HINSTANCE = *mut c_void;
type HMENU = *mut c_void;
type LRESULT = isize;
type WPARAM = usize;
type LPARAM = isize;
type UINT = u32;
type DWORD = u32;
type BOOL = i32;

const WM_DESTROY: UINT = 0x0002;
const WM_NULL: UINT = 0x0000;
const WM_APP: UINT = 0x8000;
const TRAY_CALLBACK: UINT = WM_APP + 1;

const WM_RBUTTONUP: u32 = 0x0205;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_CONTEXTMENU: u32 = 0x007B;

const NIM_ADD: DWORD = 0x0000;
const NIM_DELETE: DWORD = 0x0002;
const NIM_SETVERSION: DWORD = 0x0004;
const NOTIFYICON_VERSION_4: UINT = 4;

const NIF_MESSAGE: UINT = 0x0001;
const NIF_ICON: UINT = 0x0002;
const NIF_TIP: UINT = 0x0004;
const NIF_SHOWTIP: UINT = 0x0080;

const IDI_APPLICATION: usize = 32512;
const IDC_ARROW: usize = 32512;

const MF_STRING: UINT = 0x0000;
const MF_SEPARATOR: UINT = 0x0800;
const MF_CHECKED: UINT = 0x0008;

const TPM_LEFTALIGN: UINT = 0x0000;
const TPM_RIGHTBUTTON: UINT = 0x0002;
const TPM_RETURNCMD: UINT = 0x0100;

const MB_OK: UINT = 0x0000;
const MB_ICON_INFORMATION: UINT = 0x0040;
const MB_ICON_WARNING: UINT = 0x0030;

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Msg {
    hwnd: HWND,
    message: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
    time: DWORD,
    pt: Point,
    l_private: DWORD,
}

type WndProc = extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT;

#[repr(C)]
struct WndClassW {
    style: UINT,
    lpfn_wnd_proc: Option<WndProc>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: HICON,
    h_cursor: HCURSOR,
    hbr_background: HBRUSH,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}

// NOTIFYICONDATAW, full Windows 10/11 layout (976 bytes on x86_64)
#[repr(C)]
struct NotifyIconDataW {
    cb_size: DWORD,
    hwnd: HWND,
    u_id: UINT,
    u_flags: UINT,
    u_callback_message: UINT,
    h_icon: HICON,
    sz_tip: [u16; 128],
    dw_state: DWORD,
    dw_state_mask: DWORD,
    sz_info: [u16; 256],
    u_timeout_or_version: UINT,
    sz_info_title: [u16; 64],
    dw_info_flags: DWORD,
    guid_item: [u8; 16],
    h_balloon_icon: HICON,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(lp: *const WndClassW) -> u16;
    fn CreateWindowExW(
        ex_style: DWORD,
        class_name: *const u16,
        window_name: *const u16,
        style: DWORD,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HMENU,
        instance: HINSTANCE,
        param: *mut c_void,
    ) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT;
    fn GetMessageW(msg: *mut Msg, hwnd: HWND, min: UINT, max: UINT) -> BOOL;
    fn TranslateMessage(msg: *const Msg) -> BOOL;
    fn DispatchMessageW(msg: *const Msg) -> LRESULT;
    fn PostQuitMessage(code: i32);
    fn DestroyWindow(hwnd: HWND) -> BOOL;
    fn LoadIconW(instance: HINSTANCE, name: *const u16) -> HICON;
    fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> HCURSOR;
    fn GetCursorPos(pt: *mut Point) -> BOOL;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(menu: HMENU, flags: UINT, id: usize, text: *const u16) -> BOOL;
    fn TrackPopupMenu(
        menu: HMENU,
        flags: UINT,
        x: i32,
        y: i32,
        reserved: i32,
        hwnd: HWND,
        rect: *const c_void,
    ) -> BOOL;
    fn DestroyMenu(menu: HMENU) -> BOOL;
    fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    fn PostMessageW(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> BOOL;
    fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, flags: UINT) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(message: DWORD, data: *const NotifyIconDataW) -> BOOL;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
}

// ------------------------------------------------------------------ utilities

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Startup logging, so the tray can be verified without looking at the screen.
fn log(msg: &str) {
    use std::io::Write;
    let path = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("tray.log")))
        .unwrap_or_else(|| std::path::PathBuf::from("tray.log"));
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{msg}");
    }
}

fn resource(id: usize) -> *const u16 {
    id as *const u16
}

static DRY_RUN: AtomicBool = AtomicBool::new(false);

fn message_box(text: &str, caption: &str, flags: UINT) {
    unsafe {
        MessageBoxW(ptr::null_mut(), wide(text).as_ptr(), wide(caption).as_ptr(), MB_OK | flags);
    }
}

/// Runs a PowerShell command and returns its trimmed stdout.
fn powershell(script: &str) -> String {
    match Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script])
        .output()
    {
        Ok(out) => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        Err(e) => format!("Failed to run PowerShell: {e}"),
    }
}

const SAFE_SCRIPT: &str = concat!(
    "$ErrorActionPreference='SilentlyContinue';",
    "$b=(Get-PSDrive C).Free;",
    "npm cache clean --force | Out-Null;",
    "pnpm store prune | Out-Null;",
    "python -m pip cache purge | Out-Null;",
    "Remove-Item \"$env:LOCALAPPDATA\\npm-cache\\_npx\" -Recurse -Force;",
    "Remove-Item \"$env:USERPROFILE\\.gradle\\caches\" -Recurse -Force;",
    "Remove-Item \"$env:TEMP\\*\" -Recurse -Force;",
    "$a=(Get-PSDrive C).Free;",
    "'Freed {0:N2} GB. {1:N2} GB free now.' -f (($a-$b)/1GB), ($a/1GB)"
);

const AGGRESSIVE_SCRIPT: &str = concat!(
    "$ErrorActionPreference='SilentlyContinue';",
    "$b=(Get-PSDrive C).Free;",
    "powercfg /hibernate off | Out-Null;",
    "Dism.exe /Online /Cleanup-Image /StartComponentCleanup | Out-Null;",
    "cleanmgr /sagerun:1 | Out-Null;",
    "$a=(Get-PSDrive C).Free;",
    "'Freed {0:N2} GB. {1:N2} GB free now.' -f (($a-$b)/1GB), ($a/1GB)"
);

const DIAGNOSE_SCRIPT: &str = concat!(
    "$ErrorActionPreference='SilentlyContinue';",
    "$d=Get-PSDrive C;",
    "'Free: {0:N2} GB / Used: {1:N2} GB' -f ($d.Free/1GB), ($d.Used/1GB);",
    "'';'Top folders:';",
    "Get-ChildItem C:\\ -Force -Directory | ForEach-Object {",
    "[PSCustomObject]@{N=$_.Name;S=[math]::Round(((Get-ChildItem $_.FullName -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum)/1GB,2)}",
    "} | Sort-Object S -Descending | Select-Object -First 8 | ForEach-Object { '{0,-24} {1,8:N2} GB' -f $_.N, $_.S }"
);

fn run_safe_cleanup() {
    if DRY_RUN.load(Ordering::Relaxed) {
        message_box(
            "DRY RUN - nothing was deleted.\n\nWould run:\n\
             \n  npm cache clean --force\n  pnpm store prune\n  python -m pip cache purge\n  \
             Remove-Item %LOCALAPPDATA%\\npm-cache\\_npx -Recurse\n  \
             Remove-Item %USERPROFILE%\\.gradle\\caches -Recurse\n  \
             Remove-Item %TEMP%\\* -Recurse\n\nTurn off Dry-run to actually clean.",
            "Safe Cleanup (dry run)",
            MB_ICON_INFORMATION,
        );
        return;
    }
    let result = powershell(SAFE_SCRIPT);
    message_box(&format!("Safe Cleanup finished.\n\n{result}"), "Safe Cleanup", MB_ICON_INFORMATION);
}

fn run_aggressive_cleanup() {
    if DRY_RUN.load(Ordering::Relaxed) {
        message_box(
            "DRY RUN - nothing was deleted.\n\nWould run:\n\
             \n  powercfg /hibernate off  (removes hiberfil.sys)\n  \
             Dism /Online /Cleanup-Image /StartComponentCleanup\n  \
             cleanmgr /sagerun:1\n\nTurn off Dry-run to actually clean.",
            "Aggressive Cleanup (dry run)",
            MB_ICON_INFORMATION,
        );
        return;
    }
    let answer = message_box_confirm(
        "Aggressive Cleanup disables hibernation and cleans the Windows component store.\n\
         This can take several minutes and needs Administrator rights.\n\nContinue?",
        "Aggressive Cleanup",
    );
    if !answer {
        return;
    }
    let result = powershell(AGGRESSIVE_SCRIPT);
    message_box(&format!("Aggressive Cleanup finished.\n\n{result}"), "Aggressive Cleanup", MB_ICON_INFORMATION);
}

fn message_box_confirm(text: &str, caption: &str) -> bool {
    const MB_YESNO: UINT = 0x0004;
    const MB_ICONQUESTION: UINT = 0x0020;
    const IDYES: i32 = 6;
    unsafe {
        MessageBoxW(
            ptr::null_mut(),
            wide(text).as_ptr(),
            wide(caption).as_ptr(),
            MB_YESNO | MB_ICONQUESTION,
        ) == IDYES
    }
}

fn run_diagnose() {
    let report = powershell(DIAGNOSE_SCRIPT);
    message_box(&report, "C: drive diagnosis", MB_ICON_INFORMATION);
}

// --------------------------------------------------------------- menu + window

unsafe fn show_menu(hwnd: HWND) {
    let menu = CreatePopupMenu();

    AppendMenuW(menu, MF_STRING, 1, wide("Diagnose C: drive").as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(menu, MF_STRING, 2, wide("Safe Cleanup").as_ptr());
    AppendMenuW(menu, MF_STRING, 3, wide("Aggressive Cleanup").as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());

    let dry = DRY_RUN.load(Ordering::Relaxed);
    let dry_flags = if dry { MF_STRING | MF_CHECKED } else { MF_STRING };
    AppendMenuW(menu, dry_flags, 4, wide("Dry-run mode").as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(menu, MF_STRING, 5, wide("Exit").as_ptr());

    let mut pt = Point { x: 0, y: 0 };
    GetCursorPos(&mut pt);

    // Required so the menu closes when the user clicks elsewhere.
    SetForegroundWindow(hwnd);

    let choice = TrackPopupMenu(
        menu,
        TPM_LEFTALIGN | TPM_RIGHTBUTTON | TPM_RETURNCMD,
        pt.x,
        pt.y,
        0,
        hwnd,
        ptr::null(),
    );

    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(menu);

    match choice {
        1 => run_diagnose(),
        2 => run_safe_cleanup(),
        3 => run_aggressive_cleanup(),
        4 => {
            let now = !DRY_RUN.load(Ordering::Relaxed);
            DRY_RUN.store(now, Ordering::Relaxed);
            message_box(
                if now {
                    "Dry-run is ON. Cleanup commands will be listed, not executed."
                } else {
                    "Dry-run is OFF. Cleanup commands will actually run."
                },
                "Dry-run mode",
                MB_ICON_INFORMATION,
            );
        }
        5 => {
            DestroyWindow(hwnd);
        }
        _ => {}
    }
}

extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            TRAY_CALLBACK => {
                // With NOTIFYICON_VERSION_4 the mouse event is in the low word of lParam.
                let event = (lp as u32) & 0xFFFF;
                if event == WM_RBUTTONUP || event == WM_LBUTTONUP || event == WM_CONTEXTMENU {
                    show_menu(hwnd);
                }
                0
            }
            WM_DESTROY => {
                let mut data: NotifyIconDataW = std::mem::zeroed();
                data.cb_size = std::mem::size_of::<NotifyIconDataW>() as DWORD;
                data.hwnd = hwnd;
                data.u_id = 1;
                Shell_NotifyIconW(NIM_DELETE, &data);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

fn main() {
    unsafe {
        let instance = GetModuleHandleW(ptr::null());
        let class_name = wide("CDriveCleanerTrayWnd");
        let window_name = wide("C Drive Cleaner");

        let wc = WndClassW {
            style: 0,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: instance,
            h_icon: LoadIconW(ptr::null_mut(), resource(IDI_APPLICATION)),
            h_cursor: LoadCursorW(ptr::null_mut(), resource(IDC_ARROW)),
            hbr_background: ptr::null_mut(),
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
        };

        log("start");
        let atom = RegisterClassW(&wc);
        log(&format!("RegisterClassW -> {atom}"));
        if atom == 0 {
            message_box("Could not register the tray window class.", "C Drive Cleaner", MB_ICON_WARNING);
            return;
        }

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            window_name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            instance,
            ptr::null_mut(),
        );

        log(&format!("CreateWindowExW -> {hwnd:?}"));
        if hwnd.is_null() {
            message_box("Could not create the tray window.", "C Drive Cleaner", MB_ICON_WARNING);
            return;
        }

        let mut data: NotifyIconDataW = std::mem::zeroed();
        data.cb_size = std::mem::size_of::<NotifyIconDataW>() as DWORD;
        data.hwnd = hwnd;
        data.u_id = 1;
        data.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
        data.u_callback_message = TRAY_CALLBACK;
        data.h_icon = LoadIconW(ptr::null_mut(), resource(IDI_APPLICATION));
        let tip = wide("C Drive Cleaner - right-click for options");
        for (dst, src) in data.sz_tip.iter_mut().zip(tip.iter()) {
            *dst = *src;
        }

        let added = Shell_NotifyIconW(NIM_ADD, &data);
        log(&format!("Shell_NotifyIconW(NIM_ADD) -> {added}"));
        if added == 0 {
            message_box(
                "Could not add the tray icon.\n\nThis usually means the app was blocked by policy.",
                "C Drive Cleaner",
                MB_ICON_WARNING,
            );
            return;
        }

        data.u_timeout_or_version = NOTIFYICON_VERSION_4;
        let ver = Shell_NotifyIconW(NIM_SETVERSION, &data);
        log(&format!("NIM_SETVERSION -> {ver} (struct {} bytes)", std::mem::size_of::<NotifyIconDataW>()));

        log("entering message loop");
        let mut msg: Msg = std::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
