# AutoPin app: scope and plan

Status: **built** 2026-12-28 (version 0.0.1) and in use on this PC, after Saad approved the scope and the look. Later
changes are edited here first, with the date and reason.

## Why

On macOS each display can have its own Spaces, and Linux desktops such as GNOME can switch workspaces on one display
only. Windows switches every display together. AutoPin adds that one missing piece, using Windows' own pinning: one
display changes desktops while another stays.

## The idea

**Each display has one setting.** Primary or external makes no difference, and displays can be set in any combination:

- **Pin all:** every app on this display shows on every virtual desktop.
- **Manual:** AutoPin leaves this display alone. You pin what you want.
- **No pins:** nothing can stay pinned here. If you pin an app by hand, AutoPin removes the pin.

**An app can be an exception:** Always pin or Never pin. "No pins" is the one setting an exception can't beat:

| The app is set to | Display: Pin all | Display: Manual | Display: No pins |
|---|---|---|---|
| **Default** (no exception) | Pinned | Left alone | Not pinned |
| **Always pin** | Pinned | Pinned | Not pinned |
| **Never pin** | Not pinned | Not pinned | Not pinned |

**Pinned** and **Not pinned** are kept that way: a change made by hand is reversed within 1 second. **Left alone** means
AutoPin removes its own pins and touches nothing else.

An exception covers all of that app's windows, on every display, and is remembered until you set the app back to
Default. AutoPin never creates, removes or switches virtual desktops.

## The app

One window and a tray icon, in the same style as ThinkVision Control (Rust + Slint, light and dark).

**The look** (changed 2026-12-28: Saad chose mock B): [mocks/final.html](mocks/final.html) is the reference, and
[brand/BRAND.md](brand/BRAND.md) has the logo and colours. The displays are drawn as screens at the top, each with its
name and setting. Click one to see its three setting buttons and its apps, each with a Default / Always pin / Never pin
choice. Below are the exceptions for apps that aren't open, and Start with Windows.

The tray menu has a submenu per display, titled with its current setting ("HP E243: Pin all"), plus Open and Quit. The
chosen setting has a "✓" in its text, because Slint doesn't draw menu check marks on Windows. Closing the window leaves
AutoPin in the tray.

## Not included

Moving apps between displays, opening apps on a chosen display, exceptions for a single window, translations, winget.

## Acceptance lines

Changed 2026-12-28 after the reality test; the reasons are under "What the reality test changed".

- **A1** Each connected display has the three settings, and any combination works. A change applies within 1 second.
- **A2** The list shows each open app under its display, pinned or not, including apps on other virtual desktops. Apps
  are those Alt+Tab shows; AutoPin's own window is not listed or pinned. If only some of an app's windows are pinned,
  the row says "Some pinned".
- **A3** Exceptions follow the table above and survive a restart.
- **A4** A window dragged to another display follows that display's setting and the table above, once you let go. It
  stays on the desktop you are on.
- **A5** Each display's setting is remembered when it is unplugged, on any port or dock. A display AutoPin hasn't seen
  before starts on Manual. When displays change or the PC wakes, AutoPin waits until they have been steady for
  3 seconds. While a display is unplugged, its minimized windows stay pinned, so Windows brings them back with it. One
  you open meanwhile is unpinned and stays on the desktop you are on.
- **A6** When AutoPin stops pinning a window that hasn't been dragged (a setting or exception changed, or you quit),
  it unpins only what it pinned and puts the window back on the desktop it came from. If that desktop is gone, the
  window stays on the current one. After a crash, this happens the next time AutoPin runs, and only for windows that
  are certainly the same ones.
- **A7** If Windows refuses to pin a listed app, or pinning stops working after a Windows update, the app says so.
- **A8** On a No pins display, a pin made by hand is removed within 1 second, and the window stays on the current
  desktop. This covers both Task View choices, "this window" and "windows from this app". If the whole app was pinned,
  its windows on other displays stay pinned unless the table says otherwise.
- **A9** The setup needs no administrator prompt, refuses Windows older than 11 24H2, updates over a running copy, and
  uninstalls cleanly.

## Decisions

- **Rust + Slint**, to reuse the tray, startup and installer code of ThinkVision Control. Licence GPL-3.0-or-later.
- **The `winvd` crate instead of the DLL:** same author, built into one exe. It needs Windows 11 24H2 or later.
- **Exceptions are per app, not per window.** One rule to understand. The catch: with VS Code open on both displays,
  "Never pin" applies to both windows.
- **What counts as one app:** its store package, or otherwise its .exe file name without the folder, so updates don't
  lose the exception. Chrome web apps count as Chrome.
- **Putting windows back on their desktop (A6)** has no setting. Without it, leaving Pin all would pile windows
  from every desktop onto the current one.

## Build rules from the reality test

Measured on this PC (Windows build 26300) unless marked.

- Save a window's desktop GUID before pinning; it can't be read afterwards. To restore, make one move call, which also
  unpins.
- Check that a window is pinned right before unpinning it. Unpinning one that isn't still pulls it to the current desktop.
- `WindowNotFound` means "Windows doesn't manage this window". Skip it and try again on the next pass; it isn't an A7
  failure.
- Include a hidden (cloaked) window only if it has a real desktop ID. That tells an app on another desktop from a
  suspended system window.
- Save the process ID and start time with each pinned window, because Windows reuses window handles (documented).
- Recognise a display by model and serial number. Without a serial, or with two identical ones, add the port.
- Run the 400 ms check and all `winvd` calls on one worker thread, never the window's thread: an open tray menu freezes
  Slint's timers.
- Quit, update and uninstall share one clean-up (A6), finished within the 5 seconds the uninstaller waits.
- One hidden window, trimmed from ThinkVision Control's `monitor_events.rs`, receives close requests, display changes and
  theme changes.
- Take the single-instance code from Raasta; take the theme, controls, startup and installer from ThinkVision Control.
- If calls keep failing, for example after
  Explorer restarts, start a new worker (from the source, not tested).
- Windows ignores a window's pin while its whole app is pinned. To keep one window when removing an app pin, remove the
  app pin first, then pin the window (found while testing the build, 2026-12-28).
- Don't call `is_pinned_app` on every pass; it leaks memory in 0.0.49. Call it only for a window that reads as pinned
  and shouldn't be.
- `winvd` doesn't check the Windows build, and a mismatch can crash. On each new Windows build, first test pin, unpin
  and move in a separate process on AutoPin's own window. If that fails, don't pin, and say so (A7).

## What the reality test changed

- **A4, A6:** as first written, a dragged window would have jumped back to its old desktop.
- **A5:** a short monitor disconnect would have moved windows to the other display and lost pins there.
- **A8:** Task View has two separate kinds of pin; the first version covered only one.
- **A6:** a reused window handle could have made AutoPin act on the wrong window after a crash.
- **A2, A7:** the old script's filter hides apps on other desktops, and some windows can never be pinned.

- **A5, 2026-12-28, after the build:** Windows minimizes the windows of an unplugged display and restores them when it is
  back, but not those that moved to another desktop meanwhile. AutoPin sent them home after 3 seconds, so they stayed on
  the laptop. Measured by switching to "PC screen only" and back, with and without AutoPin.

**Still to test live:** a cable pulled by hand, sleep and wake, an Explorer restart, an app running as administrator, and
a suspended store app. Removing a whole-app pin was tested on 2026-12-28 and works.

## Plan

Built inline, in this order.

1. Done 2026-12-28: `winvd` pins, unpins and restores reliably on this PC, using test windows.
2. Done: `crates/autopin-core`: the rule table, settings and the saved list of pinned windows, with tests.
3. Done: `crates/autopin-app`: windows and displays, pinning, the window, tray, and start with Windows.
4. Done: `packaging/windows/AutoPin.iss` and `scripts/make-windows-setup.ps1`, cut down from ThinkVision Control's.
5. Done: the old startup shortcut is removed and the script stopped, so two copies don't fight. The old files stay
   on this PC and aren't published.

**Tests to keep:** the rule table (A3, A4, A8), display memory (A5), unpin only ours and restore the desktop, also after a
crash (A6), and an error never read as "pinned" (A7).

**Verification:** tests, clippy, a release build, then every acceptance line on this PC with both displays, including
install, update and uninstall.

## Setup needed

- Done: Inno Setup 6.7.3, the installer builder. Published at github.com/MrErrorSan/AutoPin.
- Done: cargo-about, which collects the licence notices that ship in the setup.
- Build the setup with `scripts/make-windows-setup.ps1`. After changing the logo, run `scripts/make-icons.py`.
