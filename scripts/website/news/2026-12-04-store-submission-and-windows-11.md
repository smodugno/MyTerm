---
title: MyTerm goes to the Microsoft Store, and RC5 meets Windows 11
slug: store-submission-and-windows-11
publish: 2026-12-04
kind: announcement
summary: MyTerm 0.1.0-rc.5 is submitted to the Microsoft Store and awaits review. We also tested RC5 by hand on Windows 11: what works and what we are fixing.
---

On 4 December 2026 we submitted [MyTerm 0.1.0-rc.5](/news/release-candidate-5) to the Microsoft Store. Microsoft's review (certification) usually takes one to three business days; we'll post again when the listing is live. Until then, Windows users can use the `.msi` or the portable `.zip` from the [download page](/download).

## Why a Store version

- **No SmartScreen warning.** Our Windows files are not code-signed yet, so Windows warns about the `.msi`; Microsoft signs Store packages on delivery.
- **Updates by Windows.** Windows installs and updates it like any other Store app; MyTerm's own update check is off there. Like every MyTerm build, it is free and needs no account.
- **Same app.** Built by the same CI from the same commit as the GitHub release.

The listing's screenshots come from the real Windows build, with made-up hosts and documentation addresses:

![The Hosts page on Windows](/assets/news/store-windows/hosts.png)
![Two PowerShell panes side by side](/assets/news/store-windows/split.png)
![The command palette](/assets/news/store-windows/palette.png)
![The Light theme](/assets/news/store-windows/light.png)

## RC5 on Windows 11, tested by hand

RC5 went through two rounds of manual tests on our new test machine with Windows 11 Enterprise 24H2.

### What works

- **Installing.** The `.msi` downloaded in Edge matches `SHA256SUMS`. Edge and SmartScreen warn that the file "isn't commonly downloaded" and the publisher is unknown, as expected for an unsigned file; Smart App Control did not block it. **About** shows 0.1.0-rc.5.
- **Local shells.** PowerShell and cmd in tabs, colours, search in the scrollback, Ctrl+Shift+C / Ctrl+Shift+V. Right-click paste works when you turn it on (**Settings › Terminal › Paste with the mouse**; off by default).
- **Tabs and panes.** Rename, duplicate, reorder, split, **Close other tabs**, Ctrl+Shift+T, and the command palette with Ctrl+Shift+P.
- **SSH, SFTP and tunnels.** Key sign-in, the host-key check on first connect (no prompt after that), download, upload with the "file already exists" choices, a local port forward and a SOCKS proxy.
- **Clipboard over Remote Desktop.** Cyrillic text goes both ways between a Mac and Windows intact.
- **Themes.** Dark, Light and High contrast; maximise, restore and the Windows 11 snap layouts (Win+Z).
- **Export.** Terminal output saved as text and as HTML.
- **Memory.** MyTerm itself used about 15 MB with no tabs and 149 MB with 30 PowerShell tabs, at 0% CPU when idle; the quit dialog counted all 30 sessions.
- **Uninstalling.** **Settings › Apps** removes the program and keeps your saved sessions.

The built-in Remote Desktop client also signed in to Windows 11 with Network Level Authentication (NLA) for the first time.

### What we found and are fixing for RC6

- **Remote Desktop sign-in card:** Tab didn't move between the user name and password fields; when a server needs NLA and no password was typed, the fields disappeared; a saved credential could be named "RDP RDP …". Fixed ([#138](https://github.com/smodugno/MyTerm/pull/138)).
- **SSH:** if a session's key file doesn't exist, MyTerm silently asks for a password instead of saying the file is missing.
- **Files panel:** when renaming a file, Ctrl+A doesn't select the old name, so the new name is added to it.
- **Title bar:** on Windows it follows the Windows light or dark mode, not MyTerm's theme.

### Not tested yet

- Updating from inside the app on Windows, and the first start with an empty profile: running now.
- 125% and 150% display scaling: it can't be changed over Remote Desktop.
- Narrator beyond the basics, and 60 tabs (the test machine has 4 GB of memory).
- X11 forwarding and Remote Desktop to another computer from inside Windows.

Found something? Tell us in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
