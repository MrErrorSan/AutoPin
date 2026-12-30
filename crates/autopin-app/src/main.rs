#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! AutoPin: some displays keep their apps on every virtual desktop while the others switch.
//! `--startup` starts in the tray; `--self-test` is run by AutoPin itself (platform/selftest.rs).
slint::include_modules!();
mod platform;
mod updates;
mod worker;

use autopin_core::engine::{AppRow, Notice, State, View};
use autopin_core::rules::{Mode, Rule};
use platform::{autostart, efficiency, events, instance, selftest};
use slint::winit_030::WinitWindowAccessor;
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::cell::{OnceCell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::time::Duration;
use worker::Command;

struct App {
    window: RefCell<Option<MainWindow>>,
    tray: RefCell<Option<Tray>>,
    view: RefCell<View>,
    /// The id of the display whose apps are shown.
    selected: RefCell<String>,
    displays: Rc<VecModel<DisplayItem>>,
    apps: Rc<VecModel<AppItem>>,
    closed: Rc<VecModel<AppItem>>,
    commands: Sender<Command>,
    updates: RefCell<updater::View>,
    updater: OnceCell<updater::Updater>,
}

thread_local! { static APP: RefCell<Option<Rc<App>>> = const { RefCell::new(None) }; }

fn with(f: impl FnOnce(&Rc<App>)) {
    let app = APP.with(|a| a.borrow().clone());
    if let Some(app) = app {
        f(&app)
    }
}

/// Changes only the rows that differ, so an open dropdown stays open while the list updates.
fn sync<T: Clone + PartialEq + 'static>(model: &VecModel<T>, rows: Vec<T>) {
    while model.row_count() > rows.len() {
        model.remove(model.row_count() - 1);
    }
    for (i, row) in rows.into_iter().enumerate() {
        match model.row_data(i) {
            Some(old) if old == row => {}
            Some(_) => model.set_row_data(i, row),
            None => model.push(row),
        }
    }
}

const MODES: [Mode; 3] = [Mode::PinAll, Mode::Manual, Mode::NoPins];
const RULES: [Rule; 3] = [Rule::Default, Rule::Always, Rule::Never];

fn index<T: PartialEq>(all: &[T], value: T) -> i32 {
    all.iter().position(|x| *x == value).unwrap_or_default() as i32
}

fn app_item(key: &str, name: &str, rule: Rule, status: &str, kind: i32) -> AppItem {
    let letter = name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    AppItem {
        key: key.into(),
        name: name.into(),
        letter: letter.into(),
        rule: index(&RULES, rule),
        status: status.into(),
        kind,
    }
}

fn open_app(row: &AppRow, mode: Mode) -> AppItem {
    let (status, kind) = match row.state {
        State::Pinned => ("Pinned", 1),
        State::CantPin => ("Can't pin", 2),
        State::SomePinned => ("Some pinned", 0),
        State::NotPinned if mode == Mode::NoPins && row.rule == Rule::Always => ("Not pinned. No pins wins here", 0),
        State::NotPinned => ("Not pinned", 0),
    };
    app_item(&row.key, &row.name, row.rule, status, kind)
}

impl App {
    fn set_mode(&self, display: i32, mode: i32) {
        let id = self.view.borrow().displays.get(display as usize).map(|d| d.display.id.clone());
        if let (Some(id), Some(mode)) = (id, MODES.get(mode as usize)) {
            let _ = self.commands.send(Command::SetMode(id, *mode));
        }
    }

    fn set_rule(&self, app: &str, name: &str, rule: i32) {
        if let Some(rule) = RULES.get(rule as usize) {
            let _ = self.commands.send(Command::SetRule { app: app.into(), name: name.into(), rule: *rule });
        }
    }

    fn select(&self, display: i32) {
        if let Some(d) = self.view.borrow().displays.get(display as usize) {
            self.selected.replace(d.display.id.clone());
        }
        self.refresh();
    }

    /// Fills the models from the view.
    fn refresh(&self) {
        let view = self.view.borrow();
        let selected = view.displays.iter().position(|d| d.display.id == *self.selected.borrow()).unwrap_or(0);
        let items = view.displays.iter().map(|d| DisplayItem {
            name: d.display.name.as_str().into(),
            detail: d.display.detail.as_str().into(),
            mode: index(&MODES, d.mode),
            laptop: d.display.laptop,
            large: d.display.large,
        });
        sync(&self.displays, items.collect());
        let apps = view.displays.get(selected).map(|d| d.apps.iter().map(|a| open_app(a, d.mode)).collect());
        sync(&self.apps, apps.unwrap_or_default());
        sync(&self.closed, view.closed.iter().map(|(k, r)| app_item(k, &r.name, r.rule, "", 0)).collect());
        let notice = match view.notice {
            Notice::None => "",
            Notice::Stopped => "Pinning doesn't work on this version of Windows. Check for an update to AutoPin.",
            Notice::NoAnswer => "Windows isn't answering. AutoPin keeps trying.",
            Notice::Settling => "Waiting for your displays to settle",
        };
        let settling = view.notice == Notice::Settling;
        if let Some(ui) = self.window.borrow().as_ref() {
            ui.set_selected(selected as i32);
            ui.set_notice(notice.into());
            ui.set_settling(settling);
            ui.set_stopped(view.notice == Notice::Stopped);
        }
        if let Some(tray) = self.tray.borrow().as_ref() {
            tray.set_settling(settling);
            tray.set_hint(if notice.is_empty() { "AutoPin".into() } else { format!("AutoPin: {notice}").into() });
        }
    }

    fn refresh_updates(&self) {
        updates::show(&self.updates.borrow(), self.window.borrow().as_ref(), self.tray.borrow().as_ref());
    }

    fn update(&self, f: impl FnOnce(&updater::Updater)) {
        if let Some(updater) = self.updater.get() {
            f(updater)
        }
    }

    fn show(self: &Rc<Self>) {
        if self.window.borrow().is_none() {
            let ui = MainWindow::new().expect("window");
            ui.set_displays(self.displays.clone().into());
            ui.set_apps(self.apps.clone().into());
            ui.set_closed(self.closed.clone().into());
            ui.set_start_with_windows(autostart::is_on());
            ui.on_select(|i| with(|a| a.select(i)));
            ui.on_set_mode(|m| with(|a| a.set_mode(a.window.borrow().as_ref().map_or(0, |w| w.get_selected()), m)));
            ui.on_set_rule(|key, name, r| with(|a| a.set_rule(&key, &name, r)));
            ui.on_set_start(|on| {
                let _ = autostart::apply(on);
                with(|a| {
                    if let Some(ui) = a.window.borrow().as_ref() {
                        ui.set_start_with_windows(autostart::is_on());
                    }
                });
            });
            ui.on_update_restart(|| with(|a| a.update(|u| u.restart())));
            ui.on_update_check(|| with(|a| a.update(|u| u.check())));
            ui.on_update_dismiss(|| with(|a| a.update(|u| u.dismiss())));
            ui.on_update_page(|| with(|a| updates::open_page(&a.updates.borrow())));
            ui.on_set_automatic(|on| with(|a| a.update(|u| u.set_automatic(on))));
            ui.window().on_close_requested(|| {
                with(|a| a.closed());
                slint::CloseRequestResponse::HideWindow
            });
            *self.window.borrow_mut() = Some(ui);
            self.refresh();
            self.refresh_updates();
        }
        if let Some(ui) = self.window.borrow().as_ref() {
            let _ = ui.show();
            ui.window().set_minimized(false);
            ui.window().with_winit_window(|w| w.focus_window());
        }
        efficiency::set_window_visible(true);
    }

    /// Frees the window; AutoPin stays in the tray. Dropped on the next loop turn, not inside its own callback.
    fn closed(&self) {
        efficiency::set_window_visible(false);
        let window = self.window.borrow_mut().take();
        slint::Timer::single_shot(Duration::ZERO, move || drop(window));
    }
}

fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("AutoPin")
}

fn main() -> Result<(), slint::PlatformError> {
    let has = |flag: &str| std::env::args().skip(1).any(|a| a == flag);
    if has(selftest::FLAG) {
        std::process::exit(if selftest::run() { 0 } else { 1 });
    }
    let instance::Start::Primary(listener) = instance::start() else { return Ok(()) };
    // Before anything is pinned: the setup replaces this copy and starts the new one.
    let Some(started) = updater::start(updates::config(), !has("--startup")) else { return Ok(()) };
    slint::BackendSelector::new().select()?;

    let commands = worker::start(
        data_dir(),
        Box::new(|view| {
            let _ = slint::invoke_from_event_loop(move || {
                with(|a| {
                    // The first view: open on the first display that isn't a laptop's own.
                    if a.view.replace(view).displays.is_empty() {
                        let view = a.view.borrow();
                        let first = view.displays.iter().find(|d| !d.display.laptop).or(view.displays.first());
                        a.selected.replace(first.map(|d| d.display.id.clone()).unwrap_or_default());
                    }
                    a.refresh();
                })
            });
        }),
    );
    let app = Rc::new(App {
        window: RefCell::default(),
        tray: RefCell::default(),
        view: RefCell::default(),
        selected: RefCell::default(),
        displays: Rc::default(),
        apps: Rc::default(),
        closed: Rc::default(),
        commands: commands.clone(),
        updates: RefCell::new(started.view().clone()),
        updater: OnceCell::new(),
    });
    APP.with(|a| *a.borrow_mut() = Some(app.clone()));

    listener.listen(|| {
        let _ = slint::invoke_from_event_loop(|| with(|a| a.show()));
    });
    let on_close = std::sync::Mutex::new(commands.clone());
    events::on_close_request(move || {
        worker::quit(&on_close.lock().unwrap_or_else(|e| e.into_inner()));
        let _ = slint::quit_event_loop();
    });

    let tray = Tray::new()?;
    tray.set_displays(ModelRc::from(app.displays.clone()));
    tray.on_open(|| with(|a| a.show()));
    tray.on_set_mode(|i, m| with(|a| a.set_mode(i, m)));
    tray.on_update_restart(|| with(|a| a.update(|u| u.restart())));
    tray.on_quit(|| {
        let _ = slint::quit_event_loop();
    });
    *app.tray.borrow_mut() = Some(tray);

    if started.open_window {
        app.show();
    } else {
        efficiency::set_window_visible(false);
    }
    // This tells the setup that this version works, and the old one is deleted. Not at once: a timer without a delay fires
    // before Slint makes the windows.
    let waiting = Rc::new(RefCell::new(Some(started)));
    let started = waiting.clone();
    slint::Timer::single_shot(Duration::from_secs(2), move || {
        let Some(started) = started.take() else { return };
        let updater = started.run(|view| {
            let _ = slint::invoke_from_event_loop(move || {
                with(|a| {
                    a.updates.replace(view);
                    a.refresh_updates();
                })
            });
        });
        with(|a| {
            let _ = a.updater.set(updater);
        });
    });
    drop(app);
    slint::run_event_loop_until_quit()?;
    // Shown until now, so it works: someone who quits within those 2 seconds must not get the old version back. The setup
    // looks every 100 ms.
    if let Some(started) = waiting.take() {
        started.run(|_| ());
        std::thread::sleep(Duration::from_millis(300));
    }

    // After a close request the worker has already gone, and this returns at once.
    worker::quit(&commands);
    if let Some(app) = APP.with(|a| a.borrow_mut().take()) {
        app.tray.borrow_mut().take();
    }
    Ok(())
}
