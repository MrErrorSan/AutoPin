//! `autopin --self-test`: tries pinning on a window of our own, in a process of its own. winvd doesn't check the Windows
//! build, and on one it doesn't know a call can crash; here that costs only this process (A7).
use super::desktops::{handle, VirtualDesktops};
use super::registry;
use autopin_core::engine::Desktops;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::time::{Duration, Instant};
use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const FLAG: &str = "--self-test";

/// What a passed test holds for: this Windows build and this version of AutoPin.
pub fn subject() -> String {
    const KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build = registry(KEY, "CurrentBuildNumber").unwrap_or_default();
    let build: String = build.as_chunks::<2>().0.iter().map(|c| c[0] as char).filter(char::is_ascii_digit).collect();
    let revision = registry(KEY, "UBR").and_then(|b| Some(u32::from_le_bytes(b.get(..4)?.try_into().ok()?)));
    format!("{build}.{} with {}", revision.unwrap_or_default(), env!("CARGO_PKG_VERSION"))
}

/// Runs the test in a child process. A crash, an error or no answer in 15 s is a failure.
pub fn passes() -> bool {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let Ok(exe) = std::env::current_exe() else { return false };
    let Ok(mut child) = Command::new(exe).arg(FLAG).creation_flags(CREATE_NO_WINDOW).spawn() else { return false };
    let end = Instant::now() + Duration::from_secs(15);
    while Instant::now() < end {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => break,
        }
    }
    let _ = child.kill();
    false
}

/// The child's side.
pub fn run() -> bool {
    let Some(window) = invisible_window() else { return false };
    let sys = &mut VirtualDesktops;
    let hwnd = window.0 as isize;
    // Windows needs a moment to take a new window in, and gives it a desktop a little after that.
    let end = Instant::now() + Duration::from_secs(5);
    let home = loop {
        if let (Ok(_), Ok(home)) = (sys.is_pinned(hwnd), sys.desktop(hwnd)) {
            break home;
        }
        if Instant::now() > end {
            return false;
        }
        pump(window);
        std::thread::sleep(Duration::from_millis(10));
    };
    let pins = sys.pin(hwnd).is_ok() && sys.is_pinned(hwnd) == Ok(true);
    let restores = sys.move_to(hwnd, &home).is_ok() && sys.is_pinned(hwnd) == Ok(false) && sys.desktop(hwnd) == Ok(home);
    let unpins = sys.pin(hwnd).is_ok() && sys.unpin(hwnd).is_ok() && sys.is_pinned(hwnd) == Ok(false);
    let reads_app_pins = sys.is_app_pinned(hwnd) == Ok(false);
    // SAFETY: our own window, on its own thread.
    let _ = unsafe { DestroyWindow(handle(hwnd)) };
    pins && restores && unpins && reads_app_pins
}

/// Fully transparent, never activated.
fn invisible_window() -> Option<HWND> {
    unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        unsafe { DefWindowProcW(h, m, w, l) }
    }
    // SAFETY: a standard window class and window for this thread.
    unsafe {
        let instance = GetModuleHandleW(None).ok()?.into();
        let class = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: instance, lpszClassName: w!("AutoPin.SelfTest"), ..Default::default() };
        RegisterClassW(&class);
        let style = WS_OVERLAPPEDWINDOW;
        let window =
            CreateWindowExW(WS_EX_LAYERED, class.lpszClassName, w!(""), style, 0, 0, 160, 80, None, None, instance, None).ok()?;
        SetLayeredWindowAttributes(window, COLORREF(0), 0, LWA_ALPHA).ok()?;
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
        Some(window)
    }
}

fn pump(window: HWND) {
    let mut msg = MSG::default();
    // SAFETY: our own window's messages, on its thread.
    unsafe {
        while PeekMessageW(&mut msg, window, 0, 0, PM_REMOVE).as_bool() {
            DispatchMessageW(&msg);
        }
    }
}
