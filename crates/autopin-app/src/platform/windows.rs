//! The open app windows (those Alt+Tab shows), on every virtual desktop, and which app each belongs to.
use super::text;
use autopin_core::engine::Window;
use std::collections::HashMap;
use std::ffi::c_void;
use windows::core::{GUID, HSTRING, PWSTR};
use windows::Win32::Foundation::{CloseHandle, BOOL, FILETIME, HANDLE, HWND, LPARAM, TRUE};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFOEXW, MONITOR_DEFAULTTONEAREST};
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::Storage::Packaging::Appx::{GetApplicationUserModelId, GetPackageFamilyName};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow, PROPERTYKEY};
use windows::Win32::UI::Shell::{
    IShellItem, IVirtualDesktopManager, SHCreateItemFromParsingName, VirtualDesktopManager, SIGDN_NORMALDISPLAY,
};
use windows::Win32::UI::WindowsAndMessaging::*;

struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: we own this handle.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

#[derive(Clone)]
struct App {
    key: String,
    name: String,
}

pub struct Scanner {
    manager: IVirtualDesktopManager,
    /// By process id and start time.
    apps: HashMap<(u32, u64), Option<App>>,
}

impl Scanner {
    /// COM must be initialised on this thread.
    pub fn new() -> windows::core::Result<Self> {
        // SAFETY: a plain in-process COM object.
        let manager = unsafe { CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_ALL)? };
        Ok(Scanner { manager, apps: HashMap::new() })
    }

    /// `display_of` maps a GDI display name to a display id. None: a window is on a display that isn't in the list
    /// (the displays are changing), or Windows doesn't answer.
    pub fn scan(&mut self, display_of: impl Fn(&str) -> Option<String>) -> Option<Vec<Window>> {
        let candidates: Vec<HWND> = top_level().into_iter().filter(|&h| is_app_window(h)).collect();
        let (mut windows, mut live) = (Vec::new(), Vec::new());
        let mut unanswered = 0;
        for &hwnd in &candidates {
            // An error or an empty id is a window Windows doesn't put on desktops, such as a suspended store app.
            // SAFETY: a stale handle only makes the call fail.
            match unsafe { self.manager.GetWindowDesktopId(hwnd) } {
                Ok(id) if id != GUID::zeroed() => {}
                Ok(_) => continue,
                Err(_) => {
                    unanswered += 1;
                    continue;
                }
            }
            let Some((pid, started)) = identity(hwnd) else { continue };
            live.push((pid, started));
            let Some(app) = self.app(hwnd, pid, started) else { continue };
            let display = display_of(&gdi_name(hwnd))?;
            let hwnd_id = hwnd.0 as isize;
            let moving = is_moving(hwnd);
            // SAFETY: a stale handle only makes the call fail.
            let minimized = unsafe { IsIconic(hwnd) }.as_bool();
            let (app, app_name) = (app.key, app.name);
            windows.push(Window { hwnd: hwnd_id, pid, started, app, app_name, display, moving, minimized });
        }
        self.apps.retain(|k, _| live.contains(k));
        // One window that isn't managed is normal; none answering out of several means Explorer is gone.
        (unanswered < candidates.len() || candidates.len() < 3).then_some(windows)
    }

    fn app(&mut self, hwnd: HWND, pid: u32, started: u64) -> Option<App> {
        let known = self.apps.entry((pid, started)).or_insert_with(|| process_app(pid)).clone()?;
        // Store apps' windows belong to one shared frame process; the window itself names the app.
        if known.key != "applicationframehost.exe" {
            return Some(known);
        }
        let id = window_app_id(hwnd)?;
        let family = id.split('!').next()?;
        Some(App { key: format!("package:{family}"), name: store_name(&id).unwrap_or_else(|| family.to_string()) })
    }
}

/// Process id and start time.
pub fn identity(hwnd: HWND) -> Option<(u32, u64)> {
    let mut pid = 0;
    // SAFETY: plain out-parameters; a dead handle gives thread id 0.
    unsafe {
        if GetWindowThreadProcessId(hwnd, Some(&mut pid)) == 0 {
            return None;
        }
        let process = Handle(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?);
        let [mut start, mut exit, mut kernel, mut user] = [FILETIME::default(); 4];
        GetProcessTimes(process.0, &mut start, &mut exit, &mut kernel, &mut user).ok()?;
        Some((pid, (start.dwHighDateTime as u64) << 32 | start.dwLowDateTime as u64))
    }
}

fn top_level() -> Vec<HWND> {
    unsafe extern "system" fn each(hwnd: HWND, list: LPARAM) -> BOOL {
        // SAFETY: `list` is the Vec below, alive for the whole enumeration.
        unsafe { (*(list.0 as *mut Vec<HWND>)).push(hwnd) };
        TRUE
    }
    let mut list: Vec<HWND> = Vec::new();
    // SAFETY: the callback runs only during this call.
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&mut list as *mut _ as isize)) };
    list
}

fn is_app_window(hwnd: HWND) -> bool {
    // SAFETY: a stale handle only makes these fail.
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || GetWindowTextLengthW(hwnd) == 0 {
            return false;
        }
        let style = WINDOW_EX_STYLE(GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32);
        if style.contains(WS_EX_TOOLWINDOW) && !style.contains(WS_EX_APPWINDOW) {
            return false;
        }
        // A dialog follows its owner. A hidden owner doesn't count: some older apps have one.
        if GetWindow(hwnd, GW_OWNER).is_ok_and(|owner| IsWindowVisible(owner).as_bool()) {
            return false;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let mut class = [0u16; 64];
        GetClassNameW(hwnd, &mut class);
        pid != std::process::id()
            && !matches!(text(&class).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd")
    }
}

fn is_moving(hwnd: HWND) -> bool {
    let mut info = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    // SAFETY: the struct carries its own size.
    unsafe {
        let thread = GetWindowThreadProcessId(hwnd, None);
        GetGUIThreadInfo(thread, &mut info).is_ok() && info.flags.contains(GUI_INMOVESIZE) && info.hwndMoveSize == hwnd
    }
}

fn gdi_name(hwnd: HWND) -> String {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    // SAFETY: cbSize says that this is the longer struct.
    let _ = unsafe { GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info.monitorInfo) };
    text(&info.szDevice)
}

/// An app is its store package, or otherwise its .exe file name without the folder, so updates don't change it.
fn process_app(pid: u32) -> Option<App> {
    // SAFETY: every buffer is passed with its length.
    unsafe {
        let process = Handle(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?);
        let (mut path, mut len) = ([0u16; 1024], 1024);
        QueryFullProcessImageNameW(process.0, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut len).ok()?;
        let path = text(&path);
        let file = path.rsplit('\\').next()?.to_lowercase();
        let named = || match file.as_str() {
            "explorer.exe" => "File Explorer".to_string(),
            _ => description(&path).unwrap_or_else(|| file.trim_end_matches(".exe").to_string()),
        };
        let (mut family, mut len) = ([0u16; 256], 256);
        if GetPackageFamilyName(process.0, &mut len, PWSTR(family.as_mut_ptr())).is_ok() {
            let (mut id, mut len) = ([0u16; 512], 512);
            let store = GetApplicationUserModelId(process.0, &mut len, PWSTR(id.as_mut_ptr())).is_ok();
            let name = store.then(|| store_name(&text(&id))).flatten().unwrap_or_else(named);
            return Some(App { key: format!("package:{}", text(&family)), name });
        }
        Some(App { name: named(), key: file })
    }
}

/// The name the Start menu shows for a store app.
fn store_name(app_id: &str) -> Option<String> {
    // SAFETY: the returned string is copied, then freed as documented.
    unsafe {
        let path = HSTRING::from(format!(r"shell:AppsFolder\{app_id}"));
        let item: IShellItem = SHCreateItemFromParsingName(&path, None).ok()?;
        let name = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let copy = name.to_string().ok();
        CoTaskMemFree(Some(name.0 as *const c_void));
        copy.filter(|n| !n.is_empty())
    }
}

/// The file description, such as "Google Chrome" for chrome.exe.
fn description(path: &str) -> Option<String> {
    let path = HSTRING::from(path);
    // SAFETY: VerQueryValueW returns pointers into `data`, which outlives them.
    unsafe {
        let size = GetFileVersionInfoSizeW(&path, None);
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(&path, 0, size, data.as_mut_ptr().cast()).ok()?;
        let query = |what: &str| {
            let (mut value, mut len) = (std::ptr::null_mut(), 0);
            VerQueryValueW(data.as_ptr().cast(), &HSTRING::from(what), &mut value, &mut len).as_bool().then_some((value, len))
        };
        let (languages, len) = query(r"\VarFileInfo\Translation")?;
        if len < 4 {
            return None;
        }
        let [language, page] = *languages.cast::<[u16; 2]>();
        let (value, len) = query(&format!(r"\StringFileInfo\{language:04x}{page:04x}\FileDescription"))?;
        let name = text(std::slice::from_raw_parts(value.cast::<u16>(), len as usize));
        Some(name.trim().to_string()).filter(|n| !n.is_empty())
    }
}

/// System.AppUserModel.ID of a window.
fn window_app_id(hwnd: HWND) -> Option<String> {
    const ID: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3), pid: 5 };
    // SAFETY: a stale handle only makes the call fail.
    let id = unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(hwnd).ok()?;
        store.GetValue(&ID).ok()?.to_string()
    };
    (!id.is_empty()).then_some(id)
}
