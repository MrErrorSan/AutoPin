//! winvd behind the engine's trait. Call it from the worker thread only: a hung Explorer blocks the caller.
use autopin_core::engine::{Desktops, PinError};
use windows::core::GUID;
use windows::Win32::Foundation::HWND;

pub struct VirtualDesktops;

pub fn handle(hwnd: isize) -> HWND {
    HWND(hwnd as *mut _)
}

pub fn guid_text(id: GUID) -> String {
    format!("{:032x}", id.to_u128())
}

fn error(e: winvd::Error) -> PinError {
    match e {
        winvd::Error::WindowNotFound => PinError::NotManaged,
        winvd::Error::DesktopNotFound | winvd::Error::ComElementNotFound => PinError::DesktopGone,
        e => PinError::Failed(format!("{e:?}")),
    }
}

impl Desktops for VirtualDesktops {
    fn is_pinned(&mut self, hwnd: isize) -> Result<bool, PinError> {
        winvd::is_pinned_window(handle(hwnd)).map_err(error)
    }
    fn desktop(&mut self, hwnd: isize) -> Result<String, PinError> {
        let desktop = winvd::get_desktop_by_window(handle(hwnd)).map_err(error)?;
        desktop.get_id().map(guid_text).map_err(error)
    }
    fn pin(&mut self, hwnd: isize) -> Result<(), PinError> {
        winvd::pin_window(handle(hwnd)).map_err(error)
    }
    fn unpin(&mut self, hwnd: isize) -> Result<(), PinError> {
        winvd::unpin_window(handle(hwnd)).map_err(error)
    }
    fn move_to(&mut self, hwnd: isize, desktop: &str) -> Result<(), PinError> {
        let id = u128::from_str_radix(desktop, 16).map_err(|_| PinError::DesktopGone)?;
        winvd::move_window_to_desktop(GUID::from_u128(id), &handle(hwnd)).map_err(error)
    }
    fn is_app_pinned(&mut self, hwnd: isize) -> Result<bool, PinError> {
        winvd::is_pinned_app(handle(hwnd)).map_err(error)
    }
    fn unpin_app(&mut self, hwnd: isize) -> Result<(), PinError> {
        winvd::unpin_app(handle(hwnd)).map_err(error)
    }
    fn identity(&mut self, hwnd: isize) -> Option<(u32, u64)> {
        super::windows::identity(handle(hwnd))
    }
}
