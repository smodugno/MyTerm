---
title: First users are trying MyTerm. Here is what they asked for
slug: first-user-feedback-and-plans
publish: 2026-12-02
kind: announcement
summary: Built-in RDP by default, copy on select and the Mac icon are fixed; password changes and custom labels are in progress. Plus RC test findings and a plan.
---

People outside the project have started using the preview builds, and they write to us in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions). Six threads came in on 1 and 2 December 2026. Thank you. This is the state on 3 December.

## What testers asked for

| Request | Status |
|---|---|
| Open RDP sessions on a Mac without Microsoft's app ([#89](https://github.com/smodugno/MyTerm/discussions/89)) | **Fixed** in [#93](https://github.com/smodugno/MyTerm/pull/93) |
| Copy on select, as in PuTTY ([#90](https://github.com/smodugno/MyTerm/discussions/90)) | **Fixed** in [#95](https://github.com/smodugno/MyTerm/pull/95) |
| Blank Dock icon on the newest macOS ([#88](https://github.com/smodugno/MyTerm/discussions/88)) | **Fixed** in [#96](https://github.com/smodugno/MyTerm/pull/96) |
| Change or forget a stored password ([#87](https://github.com/smodugno/MyTerm/discussions/87)) | In progress |
| Your own environment labels next to PROD ([#86](https://github.com/smodugno/MyTerm/discussions/86)) | In progress |
| A Git plugin ([#66](https://github.com/smodugno/MyTerm/discussions/66)) | Comes with the plugin system, later |

We write "fixed" only when the pull request is merged.

**RDP.** A tester was told to install Windows App, although MyTerm has its own RDP tab. Now RDP sessions open in that tab by default. **Settings → Remote desktop → RDP client** switches between Built-in and System app, and each session has its own **Open in** choice. Two limits remain: a session through an SSH tunnel still needs the system app, and VNC still opens in the system viewer.

**Copy on select** is a setting, off by default, with optional paste on a mouse button; pasting into PROD still asks first. The **Mac icon** now carries the format newer macOS versions expect; we have not seen the blank icon on our macOS 26, so the reporter will confirm the fix. All three fixes go into the next preview build.

**In progress.** **Change password** and **Forget password** come to the session editor and the Credentials window. Custom labels (DEV, QA, a customer name) get a colour and an optional production-like flag. Until there are plugins, `git`, `lazygit` and `tig` work in any tab.

## What the release-candidate test run found

The first release-candidate build went through independent manual testing on macOS, Windows and Linux. It found real problems, and RC1 will not ship with them:

- On macOS, saving a credential could freeze the app. **Fixed** in [#99](https://github.com/smodugno/MyTerm/pull/99).
- **Remember password** did not always work. In progress.
- One paste path into a PROD session skipped the paste guard. In progress.
- The portable Linux packages crashed on start. **Fixed** in [#107](https://github.com/smodugno/MyTerm/pull/107).
- An RDP tab did not always redraw after a resize. In progress.
- PROD dialogs could not be fully used with the keyboard. **Fixed** in [#104](https://github.com/smodugno/MyTerm/pull/104).

## Signed Mac downloads: in progress

MyTerm now has an Apple Developer account and a Developer ID certificate. Signing and notarization in CI are merged ([#98](https://github.com/smodugno/MyTerm/pull/98)), but no signed build has been checked yet. Starting with the next build, Mac downloads will be signed with Developer ID and notarized by Apple, so they open without the "damaged" or "unidentified developer" warning. We won't use the Mac App Store: its sandbox blocks shells, ssh-agent, serial ports and `~/.ssh`. We plan Homebrew instead.

## What's next and when

All of this is **planned**. The dates are rough, and dates may move.

| When (rough) | What |
|---|---|
| December 2026 | **RC1**, after the remaining fixes above. |
| December 2026 or January 2027 | **RC2**, to test signed update notifications inside the app. The owner's update signing keys are now built in ([#94](https://github.com/smodugno/MyTerm/pull/94)), so RC1 can be told that RC2 exists. |
| Q1 2027 | The Microsoft Store; Homebrew for macOS. |
| 2027 | The plugin system (and Git with it), a vault screen, built-in VNC. |

The [roadmap](/roadmap) carries the same plan.

## Tell us what is missing

Tried a preview build? Tell us what broke or what is missing in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions). Please blank out host names and addresses in screenshots.
