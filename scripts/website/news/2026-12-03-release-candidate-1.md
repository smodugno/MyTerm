---
title: MyTerm 0.1.0 release candidate 1 is out
slug: release-candidate-1
publish: 2026-12-03
kind: announcement
summary: The first release candidate, v0.1.0-rc.1: a signed and notarized Mac app, packages for Windows and Linux, and everything that landed since 1 December.
---

[MyTerm v0.1.0-rc.1](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.1) was published on GitHub on 3 December 2026. A release candidate is a build we would ship as 0.1.0 if testing finds nothing serious. It is still a pre-release: there is no stable version yet.

## Downloads

| System | Files |
|---|---|
| macOS (Apple silicon) | `.dmg`, `.zip`, or `brew install --cask smodugno/tap/MyTerm@rc` |
| Windows (x64) | `.msi`, portable `.zip` |
| Linux (x64) | `.deb`, `.rpm`, AppImage, `.tar.gz` |

The Mac app is signed with our Developer ID and notarized by Apple ([news](/news/mac-signed-and-notarized)). The Windows and Linux files are not code-signed yet, so Windows SmartScreen warns: **More info**, then **Run anyway**. Check every file against `SHA256SUMS`. The release also carries a Microsoft Store package (`.msix`) for the Store submission; MyTerm is not in the Store yet. Saved sessions, settings and keychain entries carry over from earlier previews.

## Added since our last posts

- **Workspaces:** save tabs, splits and titles by name and open them again as cold tabs that connect only when you ask. Optional: restore the last session at start, and open a whole folder or a selection at once ([#70](https://github.com/smodugno/MyTerm/pull/70)).
- **RDP in a tab:** built-in by default, so a Mac needs no Microsoft app ([#93](https://github.com/smodugno/MyTerm/pull/93)); servers without NLA such as xrdp, and GNOME's graphics pipeline ([#28](https://github.com/smodugno/MyTerm/pull/28)); copy and paste of text and files ([#74](https://github.com/smodugno/MyTerm/pull/74)).
- **Copy on select** and paste with a mouse button, both off by default ([#95](https://github.com/smodugno/MyTerm/pull/95)).
- **Crash reports** that stay on your computer, and a note at the next start. Nothing is sent anywhere ([#83](https://github.com/smodugno/MyTerm/pull/83)).
- **Signed update notices:** the update signing keys are built in and RC1's update metadata is signed, so RC1 can be told about the next release ([#94](https://github.com/smodugno/MyTerm/pull/94)).
- The **Trail** icon in Dock, Finder, Start menu and Linux launchers ([#96](https://github.com/smodugno/MyTerm/pull/96), [#108](https://github.com/smodugno/MyTerm/pull/108)).
- **Behind the scenes:** an application-wide threat model ([#92](https://github.com/smodugno/MyTerm/pull/92)), and fuzzing of the terminal and ZMODEM parsers on every CI run, which found one file-name bug ([#85](https://github.com/smodugno/MyTerm/pull/85), [#91](https://github.com/smodugno/MyTerm/pull/91)).

## Fixed

- **SSH flow control.** The built-in engine closed a channel when a fast server outran a busy tab. Now the server waits instead ([#80](https://github.com/smodugno/MyTerm/pull/80)). Passphrase checks no longer stall other tabs ([#75](https://github.com/smodugno/MyTerm/pull/75)).
- **Saved files survive a crash in the middle of a save**, and a damaged settings file is kept aside instead of being lost ([#73](https://github.com/smodugno/MyTerm/pull/73)).
- Saving a credential could freeze the window on macOS ([#99](https://github.com/smodugno/MyTerm/pull/99)).
- PROD dialogs can be used fully with the keyboard ([#104](https://github.com/smodugno/MyTerm/pull/104)).
- The portable Linux packages crashed on start ([#107](https://github.com/smodugno/MyTerm/pull/107)).
- Two RDP sessions to one host on different ports now open separate tabs ([#100](https://github.com/smodugno/MyTerm/pull/100)).

## Known issues in RC1

Custom environment labels, changing or forgetting a stored password, and fixes for the PROD paste guard, RDP resizing, large RDP clipboard files and RDP user names with spaces landed after RC1. They are in the newest preview builds and will be in RC2. The [next post](/news/since-rc1-labels-and-password-changes) has them.

## Not tested yet

- The RC1 files on Windows and Linux by hand: so far CI installs and starts them; the hands-on test run was on the build before RC1.
- The `brew install` command on a clean Mac.
- An update notice from RC1 to a newer release: it needs RC2.

Found a problem? Tell us in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
