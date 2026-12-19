---
title: MyTerm 0.1.0-rc.3: safer PROD reconnects and a keyboard-only session editor
slug: release-candidate-3
publish: 2026-12-04
kind: announcement
summary: RC3: PROD reconnects take two presses, Tab reaches every field of the session editor, clearer file conflict cards and higher-contrast colours.
---

[MyTerm v0.1.0-rc.3](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.3) was published on GitHub on 4 December 2026, right after [RC2](/news/release-candidate-2). It fixes what hand testing of RC1 and RC2 on macOS found, most of it in the places where a slip costs the most: production sessions and the keyboard. It is still a pre-release, and the newest release candidate.

## Download and check

On the [release page](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.3): `.dmg` and `.zip` for Apple silicon Macs, `.msi` and portable `.zip` for Windows x64, `.deb`, `.rpm`, AppImage and `.tar.gz` for Linux x64. The Mac app is signed and notarized by Apple; the Windows and Linux files are not code-signed yet. Check each file against `SHA256SUMS` ([how](/articles/is-MyTerm-safe-to-install)).

## Fixed

### PROD reconnect takes two presses

After a dropped connection, one press of **R** or one click on **Reconnect** connected a PROD session again. Now the first press arms and the bar says "PROD: press R again or click Reconnect". **Enter** alone never reconnects PROD, and **Esc** disarms. Other sessions still reconnect with one press ([#124](https://github.com/smodugno/MyTerm/pull/124)). A cold PROD tab from a workspace now moves with **Tab** between its card and **Connect** only.

### Tab reaches every field of the session editor

In **New session**, Tab skipped the user name and port and then circled the environment chips, so you could not create a session without the mouse. Tab now follows the order on screen, and the arrow keys choose inside a group of chips ([#128](https://github.com/smodugno/MyTerm/pull/128)).

### File conflict cards say where, and Esc works

When a download or upload meets an existing file, the card names `user@host:port`, keeps the file name whole and shortens only the folder. **Esc** answers with the safe button (Skip, or Cancel for delete). Control and bidirectional characters in remote names are shown, not interpreted, so a crafted name can't disguise itself ([#127](https://github.com/smodugno/MyTerm/pull/127)).

### Removing the PROD mark asks visibly

The second Save was deliberate but easy to miss. The buttons now read **Confirm save** and **Confirm & connect** ([#127](https://github.com/smodugno/MyTerm/pull/127)).

### Closing a busy local shell asks again

RC2 could close a shell running a program without asking. Fixed ([#122](https://github.com/smodugno/MyTerm/pull/122)).

## Added

- **Reopen closed tab** in the tab menu, for the last ten tabs, and a summary before an import writes anything ([#122](https://github.com/smodugno/MyTerm/pull/122)).

## Improved

- **High contrast:** every terminal colour reaches at least 7:1; **F2 rename** can be undone ([#122](https://github.com/smodugno/MyTerm/pull/122)).
- Release checks on the packages can no longer pass by accident ([#121](https://github.com/smodugno/MyTerm/pull/121)).

## Known issues in RC3

- **Open all** on a folder started every connection at once instead of four at a time, and a used-up password did not pause the rest ([#130](https://github.com/smodugno/MyTerm/pull/130)).
- With about 47 tabs open on macOS, a new tab could fail with "Too many open files" ([#129](https://github.com/smodugno/MyTerm/pull/129)).

Both fixes are merged and in the [preview builds](https://github.com/smodugno/MyTerm/releases), and will be in the next release candidate.

## Tested and not tested yet

- Tested by hand: RC3 on macOS (that run found the known issues), and the RC3 `.deb` on Ubuntu 26.04 under X11: terminal, clipboard, Cyrillic input, 2× scaling, dark theme.
- The fixes above have automated tests; the conflict card has not been tried against a real SFTP server yet.
- Not tested by hand: Windows (CI only), Wayland, Intel Macs.

Managing many SSH sessions? Our [guide](/docs/guides/manage-many-ssh-sessions) covers folders and environments. Tell us what you find in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
