//! The two files in %APPDATA%\AutoPin: settings.json (the user's choices) and pins.json (what we pinned, for A6).
use crate::rules::{Mode, Rule};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io, path::Path};

pub const SETTINGS: &str = "settings.json";
pub const PINS: &str = "pins.json";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// By display id. A display that isn't here is on Manual.
    pub displays: BTreeMap<String, Mode>,
    /// By app key. An app that isn't here is on Default.
    pub rules: BTreeMap<String, AppRule>,
    /// The Windows build and app version whose self-test passed.
    pub tested: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppRule {
    /// Shown while the app isn't open.
    pub name: String,
    pub rule: Rule,
}

/// A window we pinned.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pin {
    pub hwnd: isize,
    /// With `started`, proves that the handle still means the same window's process: Windows reuses handles.
    pub pid: u32,
    pub started: u64,
    /// The desktop it came from; it can't be read once the window is pinned.
    pub home: Option<String>,
    /// The display it was on when we last looked.
    pub display: String,
    /// Its display was unplugged, and the window waits for it, minimized (A5).
    #[serde(default)]
    pub waiting: bool,
}

/// A missing file is the default. A damaged one is set aside as `<name>.bad`, so it can be looked at.
pub fn load<T: Default + DeserializeOwned>(path: &Path) -> T {
    let Ok(text) = fs::read(path) else { return T::default() };
    serde_json::from_slice(&text).unwrap_or_else(|_| {
        let _ = fs::rename(path, path.with_extension("json.bad"));
        T::default()
    })
}

/// Writes beside the file, then swaps it in, so a crash never leaves half a file.
pub fn save<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    fs::rename(tmp, path)
}
