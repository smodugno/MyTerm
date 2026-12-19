---
title: MyTerm 0.1.0-rc.5: Shift shortcuts on Windows and Linux, whole commands in session logs, and update checks that find the next RC
slug: release-candidate-5
publish: 2026-12-04
kind: announcement
summary: RC5 fixes Shift shortcuts on Windows and Linux, long commands in plain-text logs and the update check. RC1 to RC4 are not told about RC5: download it once.
---

[MyTerm v0.1.0-rc.5](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.5) was published on GitHub on 4 December 2026. It fixes what testing of [RC4](/news/release-candidate-4) on Linux found: keyboard shortcuts, plain-text session logs and the update check. It is still a pre-release; there is no stable version yet.

## On RC1 to RC4? Get RC5 once by hand

With default settings, RC1 to RC4 are not told that RC5 exists: every MyTerm release so far is a pre-release, and they look for pre-releases only when **Include preview builds** is on, which it was not by default. Either download RC5 once from the [download page](/download), or open **Help › Updates…**, turn on **Include preview builds** and click **Check now**. From RC5 on, release candidates find newer release candidates by default.

## Download and check

On the [release page](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.5): `.dmg` and `.zip` for Apple silicon Macs, `.msi` and portable `.zip` for Windows x64, `.deb`, `.rpm`, AppImage and `.tar.gz` for Linux x64. The Mac app is signed and notarized by Apple; the Windows and Linux files are not code-signed yet, so Windows SmartScreen warns. Check each file against `SHA256SUMS` ([how](/articles/is-MyTerm-safe-to-install)). On a Mac, `brew install --cask smodugno/tap/MyTerm@rc` installs RC5 too.

## Fixed

### Shift shortcuts on Windows and Linux

**Ctrl+Shift+,** typed `<` into the shell instead of opening Settings, and **Alt+Shift+=** and **Alt+Shift+-** did not split the pane. Windows and Linux report Shift with a punctuation key as the shifted character without Shift, so these shortcuts never matched. Now they match that form too, and the shell no longer receives the character. macOS is unchanged ([#133](https://github.com/smodugno/MyTerm/pull/133)).

### Long commands in plain-text session logs

A command wider than the pane was stored garbled, its end written over the prompt: the log did not know the width of the pane. Now the log follows the width through every resize and replays line editing as the screen shows it: a wrapped command is one line in the log. Tested with recorded bash and zsh sessions ([#135](https://github.com/smodugno/MyTerm/pull/135)).

### The update check

- A release candidate now looks for newer release candidates by default. Stable versions still get only stable releases; your own choice and an administrator's policy still win.
- Of the signed releases, the highest version is chosen, not the first one GitHub lists.
- On Linux, a `.tar.gz` copy on a computer with the `.deb` installed is no longer taken for the `.deb` install ([#136](https://github.com/smodugno/MyTerm/pull/136)).

## Improved

- Plain-text logs in **New file** mode now get the header and footer lines that name the session, host and time. **Settings › Logging › Header and footer lines** is on by default, existing settings included. Raw logs are unchanged ([#135](https://github.com/smodugno/MyTerm/pull/135)).

## Known issues

- Where Alt+Shift switches the keyboard layout, shortcuts with Alt and Shift can't be typed: the system takes them first. Use the tab menu, the **Pane** menu or the command palette (BUG-048, open).
- The new forms use US-layout characters; on a German layout, for example, Ctrl+Shift+, still doesn't open Settings.

## Not tested yet

- Windows 11 by hand: the lab machine is still being set up. On Windows these fixes are checked by CI only; the update fix was checked live on Linux.
- Installing an update from inside the app.
- Keyboard layouts other than US, and Wayland: the Linux shortcuts were checked under X11 with simulated keys.
- Session logs from a live SSH session, and a hand re-test of these fixes on macOS.

Found something? Tell us in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
