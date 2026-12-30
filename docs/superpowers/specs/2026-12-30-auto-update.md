# Auto-update for AutoPin

**Status:** version 4, approved by the owner on 2026-12-30. Being built in AutoPin.
**Covers:** AutoPin only (changed 2026-12-30: what this file said about other apps moved to their own repositories).
**Mode:** normal change. AutoPin keeps its window, tray and setup, and gains the updater.

## In short

It works like VS Code and GitHub Desktop. Once a week the app checks GitHub, downloads an update in the background and
verifies it. A small button beside **Check now** says it is ready. **The next time the app starts, it is updated.** Nobody has to click anything;
**Restart now** is there for people who don't want to wait. If the new version won't start, the old one comes back.

## Decisions

| # | Decision | Why |
|---|---|---|
| **D1** | **Download quietly, install at the next start** | What people know from other apps. It never interrupts. Replaces "ask first" (2026-12-30) |
| **D2** | **A check once a week, on by default.** A switch turns it off for good | AutoPin's README promises "no internet connection", so that line changes |
| **D3** | **GitHub signs releases after the owner's approval. Apps trust two keys:** a daily one and a backup | Signing works from any PC. The cost: whoever takes over the GitHub account can push an update. Changed 2026-12-30, see [Releasing](#releasing-an-update). Losing one key doesn't end updates. Hard to change later: installed apps trust only the keys they were built with |
| **D4** | **The updater is a crate of its own** that knows nothing about AutoPin: `crates/updater`, described in its README | It can be tested alone and reused |
| **D5** | **GitHub builds the setup.** The owner tests that file and signs it | Public builds, and one simple release path |
| **D6** | **AutoPin is installed for one user** | It updates with no administrator prompt |

## What the user sees

**A small button beside Check now, only while there is news.** A click opens a panel above it. (Changed twice on 2026-12-30: a
wide banner with text buttons looked cheap and pushed the window's content down, and a button floating in the corner kept the
update in two places. With many apps open the button can be scrolled out of view. That's fine: the update installs anyway,
and the tray menu says it too.)

| When | Button | Panel | Tray menu |
|---|---|---|---|
| An update is downloaded | Download arrow, brand color | "AutoPin 0.0.3 is ready. It will be installed the next time AutoPin starts." **Restart now**, **What's new** | "Restart to update to 0.0.3" |
| After an update | Check mark, green | "AutoPin was updated to 0.0.3" **What's new** | |
| It didn't work | Exclamation mark, red | "AutoPin 0.0.3 didn't install. You still have AutoPin 0.0.2." **Try again**, **Download** | |

- **The first click never restarts the app.** VS Code's does, and people lost their place that way.
- **The cross** closes the panel and hides the button for that version. The tray menu and the version line below still say it.
  Esc, scrolling or a click beside the panel only closes it.
- **Only the cross and the update button are icons alone,** with a tooltip. A round arrow can mean restart, retry or check, so
  the other buttons have an icon and a word.
- No Windows notification, tray dot, progress bar or question. Links open the release page.

At the bottom of the window:

- **Update automatically**: On / Off. Off means the app never goes online by itself, and forgets an update that was waiting.
- **AutoPin 0.0.2** with the result of the last check and **Check now**, which also works with the switch off: "You have the
  latest version." or "Couldn't check for updates on GitHub."

A failed automatic check says nothing.

## How it works

1. **Check.** When 7 days have passed since the last successful check: two minutes after start, then looked at once an hour. A
   failed check is tried again an hour later.
2. **Read** `update.json` from the latest release. It holds this text and its signature together:
   ```json
   { "format": 1, "app": "AutoPin", "version": "0.0.3",
     "files": [ { "platform": "windows-x64", "min_os": 26100, "name": "AutoPin-Setup-0.0.3.exe",
                  "size": 6068957, "sha256": "…" } ] }
   ```
   It counts only if one of the two built-in keys signed it, it is for this app and this Windows version, and it is newer.
3. **Download** the setup from that version's own address, and check its size and SHA-256.
4. **Install** at the next start, or on Restart now. The file is verified again just before it runs, because it may have
   waited for days. The setup runs hidden, replaces the program and starts it again.
5. **Going back.** The setup keeps the old program and settings until the new version reports that it runs, two seconds after
   its windows are made, or when the user quits it before that. If it doesn't within 30 seconds, the old version is put back and started. The same happens when the
   setup itself fails after it replaced the program. If the old program can't be kept, nothing is replaced.
6. **A version that failed is not tried again by itself.** A newer version is, and so is Try again. Otherwise a bad release
   would fail at every start.

**Skipping versions.** Every setup holds the whole app, so version 1 goes straight to version 5. Each version must therefore
be able to read the settings of every earlier version that had the updater.

**Setup rules:** the program file is installed last, because Inno Setup doesn't undo replaced files. Only one setup runs at a
time. An app that is opened while its setup is running closes again, and the setup opens it when it is done. The old version
makes way only once the setup is at work, so an app that is opened right after an update started does the same. An update
doesn't touch the shortcuts.

*Changed 2026-12-30, after a review:* step 5, the setup rules, A10 and A12. Each was a way to lose the old version, or to show the
wrong result.

**`curl.exe`** always gets `-q` first, so it ignores a settings file planted by another program, and https only, with size and
time limits.

**Pre-releases are never offered.** GitHub's "latest release" link skips them. **Copies the setup didn't install**, such as
one in a build folder, don't update.

**Known limit:** a release that is pulled after someone downloaded it is still installed there. The fixed version replaces it
at their next weekly check.

## Releasing an update

*Changed 2026-12-30, at the owner's request:* GitHub signs, because the owner works on several PCs. Before, only the owner's PC could.

1. Push the tag. GitHub builds the setup and makes a draft, and the run then waits for the owner.
2. Try the draft's setup on any PC. `scripts/release.ps1 <version>` installs it the way the updater does.
3. Approve the run on GitHub, also from a phone. It checks that the draft still has the setup it built, signs it, uploads
   `update.json`, publishes, and checks that apps can read it.

A version number is never used twice. A release published any other way offers nothing to apps.

**A bad release:** mark it as a pre-release on GitHub, then publish a fix with a higher version.

**The keys.** The daily key and its password are secrets of the GitHub environment `release`, which only runs for version tags and
after the owner's approval. The owner keeps a copy of both keys. If the daily key is lost or stolen, the backup key takes its
place in the secrets; installed copies already trust it.

## Later, not now

| Item | When |
|---|---|
| GitHub settings: changes to `main` only through tested pull requests, version tags and published files that can't be changed, build steps pinned to exact versions, passkey sign-in | Just before the first release with the updater, each with the owner's go-ahead |
| GitHub's proof of which commit a setup was built from | After that |
| Code-signing certificate, which helps with the "Windows protected your PC" warning | When the apps are established enough to apply |
| The tray icon may not return after Explorer restarts | Its own bug, not part of the updater |

**Not included:** Windows notifications, skipping a version, beta channels, going back to an older version by choice, and
honeypots.

## Done when

- **A1** With a newer release, the app downloads it in the background and shows the update button and tray line.
- **A2** The next start installs it and opens the new version, with no click and no administrator prompt. Started with
  Windows, it stays in the tray; opened by the user, its window opens.
- **A3** Restart now does the same at once, and the window comes back with "AutoPin was updated".
- **A4** Settings are kept, and windows AutoPin had pinned are pinned again.
- **A5** A changed `update.json`, a wrong key, another app's file, the same or an older version, or a changed setup is never
  installed. Both built-in keys are accepted.
- **A6** A lost connection, a damaged file, or a setup that can't start or fails leaves the old version working, and it never
  says "updated".
- **A7** If the new version crashes or hangs at start, the old version and its settings are back within a minute, and the
  panel says so. That version isn't tried again by itself.
- **A8** With the switch off, the app goes online only for Check now.
- **A9** With no internet, the app starts and works as before and shows no error.
- **A10** Opening the app while its setup runs, or right after an update started, doesn't break the update, and it says
  "updated".
- **A11** An update that skips versions works.
- **A12** The release run refuses a draft whose setup changed and a key that apps don't trust. `release.ps1` refuses a test build
  and a version that didn't start.

## Plan for AutoPin

| File | Change |
|---|---|
| `crates/updater/` (new, MIT) | `manifest` (verify), `state` (`updates.json` and the rules), `net` (curl), `install` (verify again and run the setup), and the worker |
| `crates/autopin-app/src/main.rs`, `platform/instance.rs` | Install at start, start the worker, report that the app runs |
| `crates/autopin-app/ui/update.slint` (new) | The update button and its panel |
| `crates/autopin-app/ui/app.slint` | Switch, Check now, tray line |
| `vendor/winvd/` (new), `platform/selftest.rs` | Two older bugs that updates would have set off; see below |
| `crates/autopin-app/update-keys.txt` (new) | The two public keys |
| `packaging/windows/AutoPin.iss` | The setup rules, and going back |
| `scripts/release.ps1`, `scripts/sign-update.sh` (new), `.github/workflows/release.yml` | Try a draft; sign; publish |
| `README.md`, `site/index.html` | The privacy line and how to update |

**Tests kept:** each refusal in A5; version order; when a check is due; what a start after an update means; no second try of a
failed version; a planted curl settings file is ignored.

**Test on this PC,** before anything is published: test builds with throwaway keys and a local web server, chosen when
building. Then for real, each publish only with the owner's go-ahead: **0.0.2**, installed by hand, and a small **0.0.3** that
updates it. People on 0.0.1 must install 0.0.2 themselves once.

## Tested before building, 2026-12-30

With dummy apps and setups on this PC:

- A setup that fails halfway leaves the new program file unless that file is installed last.
- Opening the app during its install broke the update, until the setup rules above were added.
- Going back works: after a crash or a hang at start, the old version ran again after about 36 seconds with its settings. A
  healthy update took about 1 second. The setup copies the settings just before it closes the app, so it copies only
  `settings.json`, not `pins.json`, which AutoPin still changes while closing.
- `minisign`'s new default key type works with the checking library, `minisign-verify` 0.3.2.
- `curl.exe` obeyed a planted settings file, and ignored it with `-q` first.
- **AutoPin's pinning library wrote past its memory** (`winvd` 0.0.49, also in AutoPin 0.0.1). Whether it crashed depended on
  how each build was laid out, so any release could have been the one that crashes. Fixed in `vendor/winvd`.
- **AutoPin's self-test asked Windows too early** and failed 12 times out of 20 in version 0.0.1. It runs again after each
  update, so most updates would have ended with "Pinning doesn't work on this version of Windows". Fixed: 40 out of 40.
- VS Code and GitHub Desktop on this PC are both installed per user. VS Code uses Inno Setup too.
