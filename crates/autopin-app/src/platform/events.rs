//! Trimmed from thinkvision-control's monitor_events.rs: a hidden top-level window that hears the close request which
//! Windows, Restart Manager (setup) and the uninstaller send. The installer finds it by its class name.
use super::wide;
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassW, MSG, WM_ENDSESSION,
    WM_QUERYENDSESSION, WNDCLASSW, WS_OVERLAPPED,
};

static ON_CLOSE: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

/// `on_close` runs on this window's thread and must have cleaned up when it returns.
pub fn on_close_request(on_close: impl Fn() + Send + Sync + 'static) {
    let _ = ON_CLOSE.set(Box::new(on_close));
    let _ = std::thread::Builder::new().name("autopin-events".into()).spawn(|| {
        let class = wide("AutoPin.Events");
        // SAFETY: the class name outlives both calls; a standard message loop for this thread's window.
        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let wc = WNDCLASSW {
                lpfnWndProc: Some(wnd_proc),
                hInstance: instance,
                lpszClassName: class.as_ptr(),
                ..std::mem::zeroed()
            };
            RegisterClassW(&wc);
            let none = std::ptr::null_mut();
            let (class, title) = (class.as_ptr(), std::ptr::null());
            let hwnd = CreateWindowExW(0, class, title, WS_OVERLAPPED, 0, 0, 0, 0, none, none, instance, std::ptr::null());
            if hwnd.is_null() {
                return;
            }
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                DispatchMessageW(&msg);
            }
        }
    });
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_QUERYENDSESSION => return 1,
        WM_ENDSESSION if wparam != 0 => {
            if let Some(on_close) = ON_CLOSE.get() {
                on_close();
            }
            // Windows may end the process once this returns; the main thread exits it first.
            std::thread::sleep(std::time::Duration::from_secs(1));
            return 0;
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
