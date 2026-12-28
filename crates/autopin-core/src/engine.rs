//! One pass: compare every window with the rule table, pin or unpin, and say what the window should show.
use crate::rules::{want, Mode, Rule, Want};
use crate::store::{self, AppRule, Pin, Settings};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub enum PinError {
    /// Windows doesn't manage this window (yet): skip it, try again on the next pass.
    NotManaged,
    DesktopGone,
    Failed(String),
}

/// Windows' side, faked in the tests.
pub trait Desktops {
    fn is_pinned(&mut self, hwnd: isize) -> Result<bool, PinError>;
    fn desktop(&mut self, hwnd: isize) -> Result<String, PinError>;
    fn pin(&mut self, hwnd: isize) -> Result<(), PinError>;
    /// Leaves the window on the current desktop, even one that wasn't pinned: check `is_pinned` first.
    fn unpin(&mut self, hwnd: isize) -> Result<(), PinError>;
    /// Also unpins.
    fn move_to(&mut self, hwnd: isize, desktop: &str) -> Result<(), PinError>;
    fn is_app_pinned(&mut self, hwnd: isize) -> Result<bool, PinError>;
    fn unpin_app(&mut self, hwnd: isize) -> Result<(), PinError>;
    /// Process id and start time; None when the window is gone.
    fn identity(&mut self, hwnd: isize) -> Option<(u32, u64)>;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Display {
    pub id: String,
    pub name: String,
    pub detail: String,
    pub laptop: bool,
    pub large: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub hwnd: isize,
    pub pid: u32,
    pub started: u64,
    pub app: String,
    pub app_name: String,
    pub display: String,
    /// The user is dragging or resizing it: wait until they let go (A4).
    pub moving: bool,
    pub minimized: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub displays: Vec<Display>,
    pub windows: Vec<Window>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Pinned,
    NotPinned,
    SomePinned,
    CantPin,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AppRow {
    pub key: String,
    pub name: String,
    pub rule: Rule,
    pub state: State,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DisplayView {
    pub display: Display,
    pub mode: Mode,
    pub apps: Vec<AppRow>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Notice {
    #[default]
    None,
    /// Pinning failed its self-test on this version of Windows (A7).
    Stopped,
    /// Windows stopped answering, usually because Explorer is restarting.
    NoAnswer,
    /// Waiting for the displays to be steady (A5).
    Settling,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub displays: Vec<DisplayView>,
    /// Exceptions for apps that aren't open.
    pub closed: Vec<(String, AppRule)>,
    pub notice: Notice,
}

pub struct Engine {
    pub settings: Settings,
    pins: Vec<Pin>,
    dir: PathBuf,
}

impl Engine {
    pub fn load(dir: PathBuf) -> Self {
        Engine { settings: store::load(&dir.join(store::SETTINGS)), pins: store::load(&dir.join(store::PINS)), dir }
    }

    pub fn save_settings(&self) {
        let _ = store::save(&self.dir.join(store::SETTINGS), &self.settings);
    }

    fn save_pins(&self) {
        let _ = store::save(&self.dir.join(store::PINS), &self.pins);
    }

    pub fn set_mode(&mut self, display: String, mode: Mode) {
        self.settings.displays.insert(display, mode);
        self.save_settings();
    }

    pub fn set_rule(&mut self, app: String, name: String, rule: Rule) {
        if rule == Rule::Default {
            self.settings.rules.remove(&app);
        } else {
            self.settings.rules.insert(app, AppRule { name, rule });
        }
        self.save_settings();
    }

    fn mode(&self, display: &str) -> Mode {
        self.settings.displays.get(display).copied().unwrap_or_default()
    }

    fn rule(&self, app: &str) -> Rule {
        self.settings.rules.get(app).map(|r| r.rule).unwrap_or_default()
    }

    /// Brings every window in line with the rules. The flag says that Windows answered none of the calls.
    pub fn step(&mut self, snap: &Snapshot, sys: &mut impl Desktops) -> (View, bool) {
        let before = self.pins.clone();
        self.pins.retain(|p| sys.identity(p.hwnd) == Some((p.pid, p.started)));
        let (mut answered, mut failed) = (0, 0);
        let mut states = Vec::new();
        for w in &snap.windows {
            let pinned = match sys.is_pinned(w.hwnd) {
                Ok(pinned) => pinned,
                Err(PinError::NotManaged) => {
                    answered += 1;
                    continue;
                }
                Err(_) => {
                    failed += 1;
                    states.push((w, State::CantPin));
                    continue;
                }
            };
            answered += 1;
            let wanted = want(self.mode(&w.display), self.rule(&w.app));
            let state = if w.moving {
                shown(pinned)
            } else if wanted == Want::Pinned {
                self.keep_pinned(w, pinned, sys)
            } else if pinned && self.waits_for_its_display(w, snap) {
                State::Pinned
            } else {
                self.let_go(w, pinned, wanted, snap, sys)
            };
            states.push((w, state));
        }
        if self.pins != before {
            self.save_pins();
        }
        (self.view(snap, &states, Notice::None), answered == 0 && failed > 0)
    }

    /// What to show while pinning is stopped: no call is made, because one could crash (A7).
    pub fn stopped_view(&self, snap: &Snapshot) -> View {
        let state = |w: &Window| match want(self.mode(&w.display), self.rule(&w.app)) {
            Want::Pinned => State::CantPin,
            _ => State::NotPinned,
        };
        let states: Vec<_> = snap.windows.iter().map(|w| (w, state(w))).collect();
        self.view(snap, &states, Notice::Stopped)
    }

    /// Quit: takes back every pin of ours (A6).
    pub fn release(&mut self, sys: &mut impl Desktops) {
        for pin in std::mem::take(&mut self.pins) {
            if sys.identity(pin.hwnd) == Some((pin.pid, pin.started)) && sys.is_pinned(pin.hwnd) == Ok(true) {
                let _ = send_home(&pin, sys);
            }
        }
        self.save_pins();
    }

    fn position(&self, w: &Window) -> Option<usize> {
        self.pins.iter().position(|p| p.hwnd == w.hwnd)
    }

    fn keep_pinned(&mut self, w: &Window, pinned: bool, sys: &mut impl Desktops) -> State {
        let known = self.position(w);
        if pinned {
            if let Some(i) = known {
                self.pins[i].display.clone_from(&w.display);
                self.pins[i].waiting = false;
            }
            return State::Pinned;
        }
        if let Some(i) = known {
            self.pins.remove(i);
        }
        let (hwnd, pid, started) = (w.hwnd, w.pid, w.started);
        let (home, display) = (sys.desktop(hwnd).ok(), w.display.clone());
        self.pins.push(Pin { hwnd, pid, started, home, display, waiting: false });
        self.save_pins(); // before pinning: a crash in between must not leave a pin nobody owns
        if sys.pin(hwnd).is_ok() && sys.is_pinned(hwnd) == Ok(true) {
            return State::Pinned;
        }
        self.pins.pop();
        State::CantPin
    }

    /// Windows minimizes the windows of an unplugged display and restores them when it is back, except those that went
    /// to another desktop meanwhile. So ours stay pinned until then, or until the user opens them (A5).
    fn waits_for_its_display(&mut self, w: &Window, snap: &Snapshot) -> bool {
        let Some(i) = self.position(w) else { return false };
        let gone = !snap.displays.iter().any(|d| d.id == self.pins[i].display);
        let waits = gone && w.minimized && self.rule(&w.app) != Rule::Never;
        self.pins[i].waiting |= waits;
        waits
    }

    fn let_go(&mut self, w: &Window, pinned: bool, wanted: Want, snap: &Snapshot, sys: &mut impl Desktops) -> State {
        let ours = self.position(w).map(|i| self.pins.remove(i));
        if !pinned {
            return State::NotPinned;
        }
        let result = match &ours {
            None if wanted == Want::LeaveAlone => return State::Pinned,
            None => self.unpin_by_hand(w, snap, sys),
            // Dragged here, or opened here while its display is unplugged: it stays on the desktop the user is on.
            // Otherwise Windows moved it here when its display was unplugged.
            Some(p)
                if !w.minimized
                    && p.display != w.display
                    && (p.waiting || snap.displays.iter().any(|d| d.id == p.display)) =>
            {
                sys.unpin(w.hwnd)
            }
            Some(p) => send_home(p, sys),
        };
        if result.is_err() {
            self.pins.extend(ours); // still ours: try again on the next pass
            return State::Pinned;
        }
        shown(sys.is_pinned(w.hwnd) == Ok(true))
    }

    /// Removes a pin we didn't make, of either Task View kind (A8).
    fn unpin_by_hand(&self, w: &Window, snap: &Snapshot, sys: &mut impl Desktops) -> Result<(), PinError> {
        if sys.is_app_pinned(w.hwnd)? {
            // The app's other windows keep a pin of their own, unless the rules say otherwise. Windows ignores a
            // window's pin while its app is pinned, so theirs come after.
            let mut keep: Vec<isize> = Vec::new();
            for other in snap.windows.iter().filter(|o| o.hwnd != w.hwnd && o.app == w.app) {
                let wanted = want(self.mode(&other.display), self.rule(&other.app));
                if wanted != Want::NotPinned && sys.is_app_pinned(other.hwnd) == Ok(true) {
                    keep.push(other.hwnd);
                }
            }
            sys.unpin_app(w.hwnd)?;
            for hwnd in keep {
                let _ = sys.pin(hwnd);
            }
        }
        if sys.is_pinned(w.hwnd)? {
            sys.unpin(w.hwnd)?;
        }
        Ok(())
    }

    fn view(&self, snap: &Snapshot, states: &[(&Window, State)], notice: Notice) -> View {
        let displays = snap.displays.iter().map(|d| {
            let mut apps: Vec<AppRow> = Vec::new();
            for (w, state) in states.iter().filter(|(w, _)| w.display == d.id) {
                match apps.iter_mut().find(|a| a.key == w.app) {
                    Some(row) => row.state = merge(row.state, *state),
                    None => apps.push(AppRow {
                        key: w.app.clone(),
                        name: w.app_name.clone(),
                        rule: self.rule(&w.app),
                        state: *state,
                    }),
                }
            }
            apps.sort_by_cached_key(|a| (a.name.to_lowercase(), a.key.clone()));
            DisplayView { display: d.clone(), mode: self.mode(&d.id), apps }
        });
        let open = |key: &String| states.iter().any(|(w, _)| w.app == *key);
        let closed = self.settings.rules.iter().filter(|(k, _)| !open(k)).map(|(k, r)| (k.clone(), r.clone()));
        View { displays: displays.collect(), closed: closed.collect(), notice }
    }
}

fn shown(pinned: bool) -> State {
    if pinned { State::Pinned } else { State::NotPinned }
}

fn merge(a: State, b: State) -> State {
    match (a, b) {
        _ if a == b => a,
        (State::CantPin, _) | (_, State::CantPin) => State::CantPin,
        _ => State::SomePinned,
    }
}

fn send_home(pin: &Pin, sys: &mut impl Desktops) -> Result<(), PinError> {
    match &pin.home {
        Some(home) if sys.move_to(pin.hwnd, home).is_ok() => Ok(()),
        _ => sys.unpin(pin.hwnd),
    }
}

#[cfg(test)]
mod tests;
