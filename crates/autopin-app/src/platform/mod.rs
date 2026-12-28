//! Everything that talks to Windows. `instance` and `efficiency` come from Raasta, `autostart` and `events` from
//! thinkvision-control.
pub mod autostart;
pub mod desktops;
pub mod displays;
pub mod efficiency;
pub mod events;
pub mod instance;
pub mod selftest;
pub mod windows;

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// The text up to the first NUL.
pub fn text(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

/// A registry value under HKLM, as raw bytes.
pub fn registry(key: &str, value: &str) -> Option<Vec<u8>> {
    use ::windows::core::HSTRING;
    use ::windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_ANY};
    let mut buf = vec![0u8; 1024];
    let mut len = buf.len() as u32;
    // SAFETY: the buffer and its size are passed together.
    let status = unsafe {
        let (key, value) = (HSTRING::from(key), HSTRING::from(value));
        RegGetValueW(HKEY_LOCAL_MACHINE, &key, &value, RRF_RT_ANY, None, Some(buf.as_mut_ptr().cast()), Some(&mut len))
    };
    status.is_ok().then(|| {
        buf.truncate(len as usize);
        buf
    })
}
