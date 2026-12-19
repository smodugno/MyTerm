---
title: MyTerm 0.1.0-rc.2: your own environment labels and password changes
slug: release-candidate-2
publish: 2026-12-04
kind: announcement
summary: RC2 adds custom environment labels, Change and Forget for stored passwords, a stricter PROD paste guard and RDP fixes. Signed and notarized on macOS.
---

[MyTerm v0.1.0-rc.2](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.2) was published on GitHub on 4 December 2026, a few seconds before RC3. It is RC1 ([news](/news/release-candidate-1)) plus everything merged on 3 December, which our post [Since RC1](/news/since-rc1-labels-and-password-changes) describes in detail. It is still a pre-release: there is no stable version yet. If you are installing today, take [RC3](/news/release-candidate-3), which fixes the known issues below.

## Download and check

The [release page](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.2) has a `.dmg` and `.zip` for Apple silicon Macs, an `.msi` and a portable `.zip` for Windows x64, and `.deb`, `.rpm`, AppImage and `.tar.gz` for Linux x64. The Mac app is signed with our Developer ID and notarized by Apple. The Windows and Linux files are not code-signed yet, so Windows SmartScreen warns before the first start. Check every file against `SHA256SUMS`, for example with `shasum -a 256 -c SHA256SUMS --ignore-missing`; [how to check a download](/articles/is-MyTerm-safe-to-install).

## Added

### Your own environment labels

Teams name their environments in different ways: DEV, QA, UAT, a customer's name. **Settings → Hosts → Environment labels** now takes your own, each with a colour and a **production-like** switch. A production-like label gets every PROD safeguard: the paste guard, no automatic reconnect and the PROD strip, so a customer's live network is protected like your own production ([#105](https://github.com/smodugno/MyTerm/pull/105)). How PROD marking works is in the [security model](/docs/security).

### Change and Forget for a stored password

Passwords rotate. **Change password…** and **Forget password** in the session editor update or remove the password in the OS keychain without deleting the session ([#101](https://github.com/smodugno/MyTerm/pull/101)).

### Option as Meta and Alt as Meta

For Emacs and shell word movement: the left, right or both Option keys on macOS, Alt on Windows and Linux; off by default ([#106](https://github.com/smodugno/MyTerm/pull/106)).

## Fixed

- **PROD paste guard:** one command ending in a line break ran at once on PROD. Now any paste with a line break asks first ([#102](https://github.com/smodugno/MyTerm/pull/102)).
- **Remember this password** works after a typo ([#101](https://github.com/smodugno/MyTerm/pull/101)).
- **RDP:** no black desktop after a resize ([#97](https://github.com/smodugno/MyTerm/pull/97)), large clipboard files arrive with progress ([#103](https://github.com/smodugno/MyTerm/pull/103)), and user names with spaces work ([#117](https://github.com/smodugno/MyTerm/pull/117)).
- **Shift+F10** reaches the terminal program ([#106](https://github.com/smodugno/MyTerm/pull/106)).

## Improved

- **Cmd-click** on a plain web address asks before it opens; **Enter** opens the only host left in a filter, unless it is PROD; **Move Tab Left** and **Right** in the macOS Window menu ([#106](https://github.com/smodugno/MyTerm/pull/106)).
- The About window shows the new icon ([#110](https://github.com/smodugno/MyTerm/pull/110)).

## Known issues, fixed in RC3

- Closing a local shell tab could skip the question while a program was running in some shells ([#122](https://github.com/smodugno/MyTerm/pull/122)).
- On PROD, one press of Reconnect connected again after a dropped connection ([#124](https://github.com/smodugno/MyTerm/pull/124)).
- In a new session, Tab skipped the user name and port fields ([#128](https://github.com/smodugno/MyTerm/pull/128)).

## Not tested yet

- RC1 and RC2 were tested by hand on macOS; those runs found the issues above. On Windows, CI installs and starts the files; nobody has tested RC2 by hand there.
- The RC2 Linux packages by hand on a desktop.
- Large RDP clipboard files against a Windows server.
- An update notice from RC1 to RC2.

Questions or problems? Tell us in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
