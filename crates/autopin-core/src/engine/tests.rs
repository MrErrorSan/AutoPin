use super::*;
use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicU32, Ordering};

const HERE: &str = "desktop-1";

#[derive(Clone)]
struct Fake {
    app: String,
    desktop: String,
    pinned: bool,
    started: u64,
}

/// Behaves as Windows was measured to: unpinning drops a window on the current desktop, pinned or not.
#[derive(Default)]
struct Sys {
    windows: BTreeMap<isize, Fake>,
    pinned_apps: HashSet<String>,
    gone_desktops: HashSet<String>,
    refuse: bool,
    dead: bool,
}

impl Sys {
    fn get(&mut self, hwnd: isize) -> Result<&mut Fake, PinError> {
        if self.dead {
            return Err(PinError::Failed("no answer".into()));
        }
        self.windows.get_mut(&hwnd).ok_or(PinError::NotManaged)
    }
}

impl Desktops for Sys {
    fn is_pinned(&mut self, hwnd: isize) -> Result<bool, PinError> {
        let w = self.get(hwnd)?.clone();
        Ok(w.pinned || self.pinned_apps.contains(&w.app))
    }
    fn desktop(&mut self, hwnd: isize) -> Result<String, PinError> {
        Ok(self.get(hwnd)?.desktop.clone())
    }
    fn pin(&mut self, hwnd: isize) -> Result<(), PinError> {
        if self.refuse {
            return Err(PinError::Failed("refused".into()));
        }
        // Windows ignores this while the whole app is pinned.
        if !self.is_app_pinned(hwnd)? {
            self.get(hwnd)?.pinned = true;
        }
        Ok(())
    }
    fn unpin(&mut self, hwnd: isize) -> Result<(), PinError> {
        let w = self.get(hwnd)?;
        (w.pinned, w.desktop) = (false, HERE.into());
        Ok(())
    }
    fn move_to(&mut self, hwnd: isize, desktop: &str) -> Result<(), PinError> {
        if self.gone_desktops.contains(desktop) {
            return Err(PinError::DesktopGone);
        }
        let w = self.get(hwnd)?;
        (w.pinned, w.desktop) = (false, desktop.into());
        Ok(())
    }
    fn is_app_pinned(&mut self, hwnd: isize) -> Result<bool, PinError> {
        let app = self.get(hwnd)?.app.clone();
        Ok(self.pinned_apps.contains(&app))
    }
    fn unpin_app(&mut self, hwnd: isize) -> Result<(), PinError> {
        let app = self.get(hwnd)?.app.clone();
        self.pinned_apps.remove(&app);
        Ok(())
    }
    fn identity(&mut self, hwnd: isize) -> Option<(u32, u64)> {
        self.windows.get(&hwnd).map(|w| (hwnd as u32, w.started))
    }
}

/// Two displays, HP on Pin all, and a data folder of its own.
struct Pc {
    engine: Engine,
    sys: Sys,
    snap: Snapshot,
}

impl Pc {
    fn new() -> Self {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "autopin-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let display = |id: &str| Display { id: id.into(), name: id.into(), ..Display::default() };
        let mut pc = Pc {
            engine: Engine::load(dir),
            sys: Sys::default(),
            snap: Snapshot { displays: vec![display("laptop"), display("hp")], windows: vec![] },
        };
        pc.engine.set_mode("hp".into(), Mode::PinAll);
        pc
    }
    fn open(&mut self, hwnd: isize, app: &str, display: &str, desktop: &str) {
        self.sys.windows.insert(hwnd, Fake { app: app.into(), desktop: desktop.into(), pinned: false, started: 1 });
        self.snap.windows.push(Window {
            hwnd,
            pid: hwnd as u32,
            started: 1,
            app: app.into(),
            app_name: app.into(),
            display: display.into(),
            moving: false,
            minimized: false,
        });
    }
    fn step(&mut self) -> View {
        self.engine.step(&self.snap, &mut self.sys).0
    }
    fn drag(&mut self, hwnd: isize, display: &str) {
        self.snap.windows.iter_mut().find(|w| w.hwnd == hwnd).unwrap().display = display.into();
    }
    fn minimize(&mut self, hwnd: isize, minimized: bool) {
        self.snap.windows.iter_mut().find(|w| w.hwnd == hwnd).unwrap().minimized = minimized;
    }
    fn rule(&mut self, app: &str, rule: Rule) {
        self.engine.set_rule(app.into(), app.into(), rule);
    }
    /// (pinned, desktop)
    fn window(&self, hwnd: isize) -> (bool, &str) {
        let w = &self.sys.windows[&hwnd];
        (w.pinned, &w.desktop)
    }
    fn restart(&mut self) {
        self.engine = Engine::load(self.engine.dir.clone());
    }
}

impl Drop for Pc {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.engine.dir);
    }
}

/// A1, A6: leaving Pin all must not pile windows from every desktop onto the current one.
#[test]
fn leaving_pin_all_sends_windows_back_to_their_desktops() {
    let mut pc = Pc::new();
    pc.open(1, "code", "hp", "desktop-3");
    pc.step();
    assert!(pc.window(1).0);
    pc.engine.set_mode("hp".into(), Mode::Manual);
    pc.step();
    assert_eq!(pc.window(1), (false, "desktop-3"));
}

/// A6: a removed desktop must not leave the window pinned.
#[test]
fn a_gone_desktop_falls_back_to_the_current_one() {
    let mut pc = Pc::new();
    pc.open(1, "code", "hp", "desktop-3");
    pc.step();
    pc.sys.gone_desktops.insert("desktop-3".into());
    pc.engine.release(&mut pc.sys);
    assert_eq!(pc.window(1), (false, HERE));
}

/// A4: a dragged window must stay in front of the user, and only once they let go.
#[test]
fn a_dragged_window_stays_on_the_current_desktop() {
    let mut pc = Pc::new();
    pc.engine.set_mode("laptop".into(), Mode::NoPins);
    pc.open(1, "code", "hp", "desktop-3");
    pc.step();
    pc.drag(1, "laptop");
    pc.snap.windows[0].moving = true;
    pc.step();
    assert!(pc.window(1).0, "still being dragged");
    pc.snap.windows[0].moving = false;
    pc.step();
    assert_eq!(pc.window(1), (false, HERE));
}

/// A5: unplugging isn't dragging, so the window goes home; plugged back in, the setting still holds.
#[test]
fn unplugging_a_display_sends_its_windows_home_and_keeps_its_setting() {
    let mut pc = Pc::new();
    pc.open(1, "code", "hp", "desktop-3");
    pc.step();
    let hp = pc.snap.displays.pop().unwrap();
    pc.drag(1, "laptop");
    pc.step();
    assert_eq!(pc.window(1), (false, "desktop-3"));
    pc.snap.displays.push(hp);
    pc.drag(1, "hp");
    pc.restart();
    assert_eq!(pc.step().displays[1].mode, Mode::PinAll);
    assert!(pc.window(1).0);
}

/// A5: Windows minimizes the windows of an unplugged display and brings them back with it, but not those that went to
/// another desktop meanwhile. One the user opens in between is theirs again, on the desktop they opened it on.
#[test]
fn minimized_windows_of_an_unplugged_display_wait_for_it() {
    let mut pc = Pc::new();
    pc.open(1, "code", "hp", "desktop-3");
    pc.open(2, "mail", "hp", "desktop-3");
    pc.open(3, "chat", "hp", "desktop-3");
    pc.step();
    let hp = pc.snap.displays.pop().unwrap();
    for hwnd in 1..=3 {
        pc.drag(hwnd, "laptop");
        pc.minimize(hwnd, true);
    }
    pc.step();
    assert!(pc.window(1).0 && pc.window(2).0, "pinned until the display is back");
    pc.minimize(2, false);
    pc.rule("chat", Rule::Never);
    pc.step();
    assert_eq!(pc.window(2), (false, HERE), "opened on the laptop");
    assert_eq!(pc.window(3), (false, "desktop-3"), "Never pin doesn't wait");
    pc.snap.displays.push(hp);
    pc.drag(1, "hp");
    pc.minimize(1, false);
    pc.step();
    assert!(pc.window(1).0);
    // Back to normal: changing the setting sends it home again.
    pc.engine.set_mode("hp".into(), Mode::Manual);
    pc.step();
    assert_eq!(pc.window(1), (false, "desktop-3"));
}

/// A6: a pin made by hand isn't ours to remove on Manual, or when we quit.
#[test]
fn hand_made_pins_survive_manual_and_quit() {
    let mut pc = Pc::new();
    pc.open(1, "code", "hp", HERE);
    pc.sys.windows.get_mut(&1).unwrap().pinned = true;
    pc.step();
    pc.engine.set_mode("hp".into(), Mode::Manual);
    pc.step();
    pc.engine.release(&mut pc.sys);
    assert!(pc.window(1).0);
}

/// A8: "no app can be pinned on that display", whatever the exception says.
#[test]
fn no_pins_removes_hand_made_pins_and_beats_always() {
    let mut pc = Pc::new();
    pc.engine.set_mode("laptop".into(), Mode::NoPins);
    pc.open(1, "code", "laptop", HERE);
    pc.rule("code", Rule::Always);
    pc.sys.windows.get_mut(&1).unwrap().pinned = true;
    let view = pc.step();
    assert!(!pc.window(1).0);
    assert_eq!(view.displays[0].apps[0].state, State::NotPinned);
}

/// A8: Task View's app-wide pin goes too, but the app's window on another display keeps showing everywhere.
#[test]
fn no_pins_removes_an_app_wide_pin_without_losing_the_other_display() {
    let mut pc = Pc::new();
    pc.engine.set_mode("hp".into(), Mode::Manual);
    pc.engine.set_mode("laptop".into(), Mode::NoPins);
    pc.open(1, "code", "laptop", HERE);
    pc.open(2, "code", "hp", HERE);
    pc.sys.pinned_apps.insert("code".into());
    pc.step();
    assert!(pc.sys.pinned_apps.is_empty());
    assert_eq!((pc.window(1).0, pc.window(2).0), (false, true));
}

/// Unpinning a window that isn't pinned pulls it to the current desktop: it must never be asked for.
#[test]
fn an_unpinned_window_on_another_desktop_is_left_there() {
    let mut pc = Pc::new();
    pc.engine.set_mode("laptop".into(), Mode::NoPins);
    pc.open(1, "code", "laptop", "desktop-3");
    pc.rule("code", Rule::Never);
    pc.step();
    assert_eq!(pc.window(1), (false, "desktop-3"));
}

/// A3: exceptions are kept across restarts, and listed while the app is closed.
#[test]
fn exceptions_survive_a_restart() {
    let mut pc = Pc::new();
    pc.open(1, "slack", "hp", HERE);
    pc.rule("slack", Rule::Never);
    pc.rule("teams", Rule::Always);
    pc.restart();
    let view = pc.step();
    assert!(!pc.window(1).0);
    assert_eq!(view.closed.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["teams"]);
}

/// A6: after a crash our pins are still ours, with their desktops.
#[test]
fn pins_are_recognised_after_a_crash() {
    let mut pc = Pc::new();
    pc.open(1, "code", "hp", "desktop-3");
    pc.step();
    pc.restart();
    pc.engine.set_mode("hp".into(), Mode::Manual);
    pc.step();
    assert_eq!(pc.window(1), (false, "desktop-3"));
}

/// A6: Windows reuses handles; a new window with an old handle isn't ours.
#[test]
fn a_reused_handle_is_not_our_window() {
    let mut pc = Pc::new();
    pc.open(1, "code", "hp", "desktop-3");
    pc.step();
    pc.sys.windows.insert(1, Fake { app: "other".into(), desktop: HERE.into(), pinned: true, started: 2 });
    pc.restart();
    pc.engine.release(&mut pc.sys);
    assert_eq!(pc.window(1), (true, HERE));
}

/// A7: the old script read an error as "already pinned" and said nothing.
#[test]
fn errors_are_never_read_as_pinned() {
    let mut pc = Pc::new();
    pc.open(1, "code", "hp", "desktop-3");
    pc.sys.refuse = true;
    assert_eq!(pc.step().displays[1].apps[0].state, State::CantPin);
    pc.sys.refuse = false;
    pc.sys.dead = true;
    let (view, no_answer) = pc.engine.step(&pc.snap, &mut pc.sys);
    assert!(no_answer);
    assert_eq!(view.displays[1].apps[0].state, State::CantPin);
}

/// A2: one row per app and display, with the mixed case named.
#[test]
fn a_row_says_when_only_some_windows_are_pinned() {
    let mut pc = Pc::new();
    pc.open(1, "chrome", "laptop", HERE);
    pc.open(2, "chrome", "laptop", HERE);
    pc.sys.windows.get_mut(&1).unwrap().pinned = true;
    let view = pc.step();
    assert_eq!(view.displays[0].apps.len(), 1);
    assert_eq!(view.displays[0].apps[0].state, State::SomePinned);
}
