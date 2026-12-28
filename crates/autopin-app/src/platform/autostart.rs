//! Start with Windows: the HKCU Run value.
use crate::platform::wide;
use std::io;
use windows_sys::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows_sys::Win32::System::Registry::{RegDeleteKeyValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE: &str = "AutoPin";

pub fn apply(enabled: bool) -> io::Result<()> {
    let key = wide(RUN_KEY);
    let name = wide(VALUE);
    let status = if enabled {
        let exe = std::env::current_exe()?;
        let data = wide(&format!("\"{}\" --startup", exe.display()));
        // SAFETY: NUL-terminated strings; the byte count covers `data` including its NUL.
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                data.as_ptr().cast(),
                (data.len() * 2) as u32,
            )
        }
    } else {
        // SAFETY: NUL-terminated strings.
        match unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) } {
            ERROR_FILE_NOT_FOUND => 0,
            status => status,
        }
    };
    if status == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(status as i32))
    }
}

pub fn is_on() -> bool {
    use windows_sys::Win32::System::Registry::{RegGetValueW, RRF_RT_REG_SZ};
    let (key, name) = (wide(RUN_KEY), wide(VALUE));
    let none = std::ptr::null_mut();
    // SAFETY: NUL-terminated strings; no data is asked for.
    unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, none, none.cast(), none.cast()) == 0 }
}
