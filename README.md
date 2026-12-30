<p align="center"><img src="docs/superpowers/specs/brand/logo.svg" width="96" alt="AutoPin logo: a butterfly"></p>

<h1 align="center">AutoPin</h1>

<p align="center">
  <b>Virtual desktops per monitor for Windows 11.</b><br>
  Keep one monitor still while the others switch virtual desktops.<br>
  <a href="https://mrerrorsan.github.io/AutoPin/">Website, with a live demo</a>
</p>

<p align="center">
  <a href="../../releases/latest"><img src="https://img.shields.io/github/v/release/MrErrorSan/AutoPin?label=download" alt="Download the latest release"></a>
  <a href="../../actions/workflows/ci.yml"><img src="https://github.com/MrErrorSan/AutoPin/actions/workflows/ci.yml/badge.svg" alt="Build status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-GPL--3.0-blue" alt="Licence: GPL 3.0"></a>
</p>

<p align="center">
  <img src="docs/screenshots/autopin.png" width="440" alt="AutoPin's window: two monitors drawn as screens, the second one set to Pin all, with Visual Studio Code pinned to every virtual desktop">
</p>

When you switch virtual desktops, Windows switches **every monitor at once**. If your chat, music or dashboard lives on a
second monitor, it disappears each time. The usual fix is to open Task View, right-click each window and choose
**Show this window on all desktops**, again for every new window.

AutoPin does that for you. Tell it which monitor should stay the same, and it pins every window there, as it opens.

## Features

- **A setting for each monitor**, main or secondary, in any combination.
- **Exceptions for apps:** always pin one, or never pin it, whichever monitor it is on.
- **Follows your windows:** drag one to another monitor and it takes on that monitor's setting.
- **Remembers your monitors** when you unplug them, on any port or dock.
- **Cleans up:** when you quit, AutoPin's pins are removed and windows go back to their own desktops.
- **Small and private:** a tray app using about 35 MB of memory. No account and no ads. It goes online only to check
  GitHub for an update once a week, and you can turn that off.

## Install

You need Windows 11 version 24H2 or later, 64-bit. Administrator rights aren't needed.

Paste this into PowerShell. It installs the latest release and opens AutoPin:

```powershell
irm https://raw.githubusercontent.com/MrErrorSan/AutoPin/main/install.ps1 | iex
```

Then click the monitor that should stay the same, and choose **Pin all**.

Prefer to download it yourself? Get `AutoPin-Setup-<version>.exe` from [the latest release](../../releases/latest) and run
it. It isn't code-signed yet, so if SmartScreen warns, choose **More info → Run anyway**.

AutoPin updates itself: it downloads a new version quietly and installs it the next time it starts. Version 0.0.1 can't do
that yet, so run the command above once more. To remove AutoPin, uninstall it from **Settings → Apps**.

## Use it

Each monitor has one setting:

| Setting | What happens on that monitor |
|---|---|
| **Pin all** | Every app shows on all virtual desktops |
| **Manual** | You pin what you want. New monitors start here |
| **No pins** | Nothing stays pinned |

An app can be an exception on every monitor: **Always pin** or **Never pin**. On a "No pins" monitor, "No pins" wins.

Closing the window leaves AutoPin in the tray, where you can also change each monitor's setting. Turn on
**Start with Windows** to have it ready when you sign in.

## Questions

**Can Windows 11 have separate virtual desktops on each monitor?**
Not by itself: switching always changes every monitor. AutoPin gets you the most wanted part, one monitor that stays while
the others switch. It doesn't give each monitor its own list of desktops, as macOS Spaces can.

**How do I keep my second monitor the same when I switch desktops?**
Set that monitor to **Pin all**.

**How do I show an app on all desktops automatically?**
Open it, then set it to **Always pin** in AutoPin. It is remembered, so it's pinned the next time you open it too.

**What happens when I unplug a monitor?**
Windows minimizes its windows and brings them back when you plug it in again. AutoPin keeps them pinned meanwhile. One you
open on another monitor in between follows that monitor.

**Does it work on Windows 10?**
No. It needs Windows 11 24H2 or later.

**Could a Windows update break it?**
It could: Microsoft doesn't document the part of Windows that pins windows. After each update, AutoPin first tests pinning
on a window of its own. If that fails, it stops pinning and tells you.

Something else? [Open an issue](../../issues).

## Build from source

With [Rust](https://rustup.rs) installed:

```powershell
cargo run --release -p autopin-app
cargo test --workspace
```

`scripts\make-windows-setup.ps1` builds the setup; it lists what it needs at the top. The design is in
[the spec](docs/superpowers/specs/2026-12-28-autopin-app.md).

## Licence

[GPL-3.0-or-later](LICENSE). Made with [Slint](https://slint.dev) and
[winvd](https://github.com/Ciantic/VirtualDesktopAccessor).

Not affiliated with Microsoft. Windows is a trademark of Microsoft.
