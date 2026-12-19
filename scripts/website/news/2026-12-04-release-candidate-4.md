---
title: MyTerm 0.1.0-rc.4: dozens of tabs without "Too many open files", and Open all four at a time
slug: release-candidate-4
publish: 2026-12-04
kind: announcement
summary: RC4 lifts the open-file limit, so dozens of tabs no longer fail with "Too many open files", and Open all really signs in four hosts at a time.
---

[MyTerm v0.1.0-rc.4](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.4) was published on GitHub on 4 December 2026. It fixes the two known issues of [RC3](/news/release-candidate-3), both found by hand testing RC3 on macOS, and changes nothing else. It is still a pre-release: there is no stable version yet.

## Download and check

On the [release page](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.4): `.dmg` and `.zip` for Apple silicon Macs, `.msi` and portable `.zip` for Windows x64, `.deb`, `.rpm`, AppImage and `.tar.gz` for Linux x64. The Mac app is signed and notarized by Apple; the Windows and Linux files are not code-signed yet, so Windows SmartScreen warns. Check each file against `SHA256SUMS` ([how](/articles/is-MyTerm-safe-to-install)).

## Fixed

### Dozens of tabs without "Too many open files"

With 47 tabs open (30 SSH sessions from **Open all** and 17 local shells), the next local shell failed with "Too many open files (os error 24)", and again on retry. A Mac app started from the Finder or the Dock gets a soft limit of 256 open files, and MyTerm never raised it, while every terminal tab holds a few file descriptors. Now MyTerm raises its own soft limit at start, to the hard limit but at most 10,240, on macOS and Linux. It never lowers the limit and never fails to start because of it. Windows has no such limit ([#129](https://github.com/smodugno/MyTerm/pull/129)).

### Open all signs in four hosts at a time

**Open all** on a folder of 12 hosts said four were connecting and eight waiting, yet the server saw all 12 connections before any password was typed. When a password failed again and again, nothing stopped. Four at a time matters on real networks: OpenSSH starts refusing unauthenticated connections beyond its `MaxStartups` setting, and one wrong password tried on many hosts can lock an account. Now a tab keeps its place until its sign-in ends: signed in, failed, out of attempts, disconnected or closed. A password prompt that is still open keeps the place too. A failed sign-in pauses the rest, with **Resume** and **Cancel the rest**, even if you had closed that bar. PROD sessions never join the queue ([#130](https://github.com/smodugno/MyTerm/pull/130)).

## Improved

- Each terminal tab uses one file descriptor fewer: 4 instead of 5 on macOS, measured by a test ([#129](https://github.com/smodugno/MyTerm/pull/129)).
- If the limit is reached anyway, the message names it and the number of open terminals, and suggests closing tabs.
- A paused **Open all** with nothing in progress stops its timer, so an idle window does no work ([#130](https://github.com/smodugno/MyTerm/pull/130)).

## Added

- `MyTerm_DEBUG_FDS=1` prints the open-file limit before and after the raise, for bug reports.

## Not tested yet

- Both fixes have regression tests: one lowers the limit to 256 and then opens 70 local terminal sessions; the other counts accepted connections in a simulated lab and fails with 12 instead of 4 on the old code.
- Not repeated by hand yet: the signed app from the Finder with 47 or more real tabs, and **Open all** against a real SSH server with a wrong password.
- Windows and Linux: CI only for these fixes.

Working with large inventories? See our guide to [managing many SSH sessions](/docs/guides/manage-many-ssh-sessions), and tell us what you find in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
