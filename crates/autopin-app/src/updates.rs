//! Joins the shared updater to AutoPin: its names and keys, and what the window and tray show.
use crate::{MainWindow, Tray};
use updater::{Banner, Check, Config, View};

const REPO: &str = "MrErrorSan/AutoPin";

pub fn config() -> Config {
    let keys = option_env!("AUTOPIN_TEST_KEY").unwrap_or(include_str!("../update-keys.txt"));
    let folder = |var: &str| std::path::PathBuf::from(std::env::var_os(var).unwrap_or_default()).join("AutoPin");
    Config {
        app: "AutoPin",
        repo: REPO,
        // The AppId in packaging/windows/AutoPin.iss.
        app_id: "{B2D1A5C7-3F0E-4B8E-9A64-7C1E5D20F9A3}",
        version: env!("CARGO_PKG_VERSION"),
        keys: keys.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect(),
        state: folder("APPDATA").join("updates.json"),
        downloads: folder("LOCALAPPDATA").join("update"),
        may_install: || true,
        // Set only when building for a test on this PC; scripts/release.ps1 refuses such a build.
        test_feed: option_env!("AUTOPIN_TEST_FEED"),
    }
}

const NO_ANSWER: &str = "Couldn't check for updates on GitHub.";

pub fn show(view: &View, window: Option<&MainWindow>, tray: Option<&Tray>) {
    const NOW: &str = env!("CARGO_PKG_VERSION");
    let unchecked = view.check == Check::Failed;
    let (kind, title, message, row) = match &view.banner {
        Banner::None => (0, String::new(), String::new(), String::new()),
        Banner::Ready(v) => (
            1,
            format!("AutoPin {v} is ready"),
            "It will be installed the next time AutoPin starts.".into(),
            format!("{v} is ready and will be installed the next time AutoPin starts."),
        ),
        Banner::Updated(v) => (2, format!("AutoPin was updated to {v}"), String::new(), String::new()),
        Banner::Failed(v) if unchecked => (3, format!("AutoPin {v} didn't install"), NO_ANSWER.into(), String::new()),
        Banner::Failed(v) => (
            3,
            format!("AutoPin {v} didn't install"),
            format!("You still have AutoPin {NOW}."),
            format!("The update to {v} didn't install."),
        ),
    };
    if let Some(ui) = window {
        ui.set_update_kind(if view.dismissed { 0 } else { kind });
        ui.set_update_title(title.into());
        ui.set_update_message(message.into());
        ui.set_version(NOW.into());
        ui.set_updatable(view.installed);
        ui.set_automatic(view.automatic);
        ui.set_checking(view.check == Check::Checking);
        ui.set_check_result(match view.check {
            _ if !view.installed => "This copy doesn't update itself.".into(),
            Check::Idle => row.into(),
            Check::Checking => "Checking for updates…".into(),
            Check::UpToDate => "You have the latest version.".into(),
            Check::Failed => NO_ANSWER.into(),
        });
    }
    if let Some(tray) = tray {
        let ready = if let Banner::Ready(v) = &view.banner { v.as_str() } else { "" };
        tray.set_update(ready.into());
    }
}

/// The page of the version the banner is about.
pub fn open_page(view: &View) {
    let page = match &view.banner {
        Banner::Ready(v) | Banner::Updated(v) | Banner::Failed(v) => format!("tag/v{v}"),
        Banner::None => "latest".into(),
    };
    let url = windows::core::HSTRING::from(format!("https://github.com/{REPO}/releases/{page}"));
    use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    // SAFETY: NUL-terminated strings that outlive the call.
    unsafe { ShellExecuteW(None, windows::core::w!("open"), &url, None, None, SW_SHOWNORMAL) };
}
