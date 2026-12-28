//! The one thread that scans windows and makes every pinning call, away from the UI: an open tray menu freezes Slint's
//! timers, and a hung Explorer blocks whoever calls it.
use crate::platform::{desktops::VirtualDesktops, displays, selftest, windows::Scanner};
use autopin_core::engine::{Engine, Notice, Snapshot, View};
use autopin_core::rules::{Mode, Rule};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

const PASS: Duration = Duration::from_millis(400);
/// How long the displays must be steady after a change or a wake (A5).
const SETTLE: Duration = Duration::from_secs(3);
/// Passes without an answer before this thread, and its COM connections with it, is replaced.
const NO_ANSWER: u32 = 5;

pub enum Command {
    SetMode(String, Mode),
    SetRule { app: String, name: String, rule: Rule },
    /// Take our pins back, then answer.
    Quit(Sender<()>),
}

type OnView = Box<dyn Fn(View) + Send>;

pub fn start(dir: PathBuf, on_view: OnView) -> Sender<Command> {
    let (commands, inbox) = channel();
    thread::spawn(move || {
        let mut state = Some(Worker::new(dir, inbox, on_view));
        while let Some(worker) = state.take() {
            // A new thread connects to Explorer afresh; winvd keeps its connections per thread.
            state = thread::spawn(move || worker.run()).join().ok().flatten();
        }
    });
    commands
}

/// Asks the worker to clean up, and waits for at most 4 s: the uninstaller waits 5.
pub fn quit(commands: &Sender<Command>) {
    let (done, wait) = channel();
    if commands.send(Command::Quit(done)).is_ok() {
        let _ = wait.recv_timeout(Duration::from_secs(4));
    }
}

struct Worker {
    engine: Engine,
    inbox: Receiver<Command>,
    on_view: OnView,
    shown: View,
    stopped: bool,
    displays: Vec<(String, autopin_core::engine::Display)>,
    settled_at: Instant,
    last_pass: Instant,
    unanswered: u32,
}

impl Worker {
    fn new(dir: PathBuf, inbox: Receiver<Command>, on_view: OnView) -> Self {
        let mut engine = Engine::load(dir);
        let subject = selftest::subject();
        let stopped = engine.settings.tested != subject && !selftest::passes();
        if !stopped && engine.settings.tested != subject {
            engine.settings.tested = subject;
            engine.save_settings();
        }
        let now = Instant::now();
        let (shown, displays) = (View::default(), vec![]);
        Worker { engine, inbox, on_view, shown, stopped, displays, settled_at: now, last_pass: now, unanswered: 0 }
    }

    /// Returns itself when a new thread should take over, None after Quit.
    fn run(mut self) -> Option<Self> {
        // SAFETY: once per thread; the thread ends with its COM objects dropped.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let mut scanner = Scanner::new().ok();
        loop {
            self.pass(scanner.as_mut());
            if self.unanswered >= NO_ANSWER {
                self.unanswered = 0;
                thread::sleep(Duration::from_secs(1));
                return Some(self);
            }
            match self.inbox.recv_timeout(PASS) {
                Ok(Command::SetMode(display, mode)) => self.engine.set_mode(display, mode),
                Ok(Command::SetRule { app, name, rule }) => self.engine.set_rule(app, name, rule),
                Ok(Command::Quit(done)) => {
                    if !self.stopped {
                        self.engine.release(&mut VirtualDesktops);
                    }
                    let _ = done.send(());
                    return None;
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return None,
            }
        }
    }

    fn pass(&mut self, scanner: Option<&mut Scanner>) {
        let now = Instant::now();
        let displays = displays::connected();
        // A long gap between passes is the PC waking up.
        let woke = now - self.last_pass > SETTLE;
        self.last_pass = now;
        if (displays != self.displays && !self.displays.is_empty()) || woke || displays.is_empty() {
            self.settled_at = now + SETTLE;
        }
        self.displays = displays;
        if now < self.settled_at {
            return self.show(View { notice: Notice::Settling, ..self.shown.clone() });
        }
        let id_of = |gdi: &str| self.displays.iter().find(|(name, _)| name == gdi).map(|(_, d)| d.id.clone());
        let Some(windows) = scanner.and_then(|s| s.scan(id_of)) else { return self.no_answer(None) };
        let snap = Snapshot { displays: self.displays.iter().map(|(_, d)| d.clone()).collect(), windows };
        if self.stopped {
            return self.show(self.engine.stopped_view(&snap));
        }
        match self.engine.step(&snap, &mut VirtualDesktops) {
            (view, true) => self.no_answer(Some(view)),
            (view, false) => {
                self.unanswered = 0;
                self.show(view);
            }
        }
    }

    /// One miss is normal while windows open and displays change, so only a run of them is shown.
    fn no_answer(&mut self, view: Option<View>) {
        self.unanswered += 1;
        if self.unanswered >= NO_ANSWER {
            self.show(View { notice: Notice::NoAnswer, ..view.unwrap_or_else(|| self.shown.clone()) });
        }
    }

    fn show(&mut self, view: View) {
        if view != self.shown {
            self.shown = view.clone();
            (self.on_view)(view);
        }
    }
}
