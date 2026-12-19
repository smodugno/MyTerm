---
title: X11 forwarding, an SSH keys tab, and downloads that start on a clean system
slug: x11-forwarding-and-ssh-keys
publish: 2026-11-30
kind: announcement
summary: X11 forwarding in both SSH engines, an SSH keys tab that generates and deploys keys, a preview after every merge, and Windows and macOS download fixes.
---

All of this landed in main on 30 November 2026. New features are first slices, marked partial. X11 forwarding, the SSH keys tab and the SFTP fixes go into the next preview build; the other fixes are already in the [preview build](/download) of 30 November.

## Added

### X11 forwarding

A session's Advanced settings have **X11 forwarding** and, under it, **Trusted X11** ([#50](https://github.com/smodugno/MyTerm/pull/50)).

- Untrusted is the default: remote X programs are limited by the X SECURITY extension, and never quietly made trusted.
- Both SSH engines support it. The built-in engine checks a random cookie on every X connection before anything reaches your X server.
- MyTerm finds your X server (XQuartz, Xorg, XWayland, WSLg, VcXsrv, X410). Without one the pane says why.
- Making a PROD session trusted asks for a second Save.

Checked by hand from macOS with XQuartz to an Ubuntu server, and in CI with both engines against a real OpenSSH server and Xvfb. [Details](https://github.com/smodugno/MyTerm/blob/main/docs/user/X11_FORWARDING.md).

### SSH keys and known hosts

**Tools → SSH keys and known hosts** ([#51](https://github.com/smodugno/MyTerm/pull/51)):

- **Keys** in `~/.ssh` with type, fingerprints, certificate expiry and problems, such as a `.pub` that doesn't match its private key. The private key is never shown or copied.
- **Generate** Ed25519, ECDSA or RSA keys. Existing files are never overwritten.
- **Agent**: the keys your ssh-agent or Pageant holds.
- **Known hosts**: filter and remove entries. You confirm by typing the end of the fingerprint; every other line stays as it was.
- **Deploy…** adds a public key to a host's `authorized_keys` over an open SSH tab, with no second sign-in ([#52](https://github.com/smodugno/MyTerm/pull/52)). The card shows the account and host key first; the file is never rewritten. Built-in engine tabs only.

### Builds and the project

- Every merge to main now publishes an unsigned preview, only when all eight packages pass their checks ([#56](https://github.com/smodugno/MyTerm/pull/56)). The app's updater never offers previews.
- The name MyTerm is reserved in the Microsoft Store and the Store package is built ([#44](https://github.com/smodugno/MyTerm/pull/44), [#45](https://github.com/smodugno/MyTerm/pull/45)). It is not submitted yet.
- User research added 10 items to the feature list ([#47](https://github.com/smodugno/MyTerm/pull/47)), and the docs pages were refreshed ([#49](https://github.com/smodugno/MyTerm/pull/49)).

## Fixed

- **Windows downloads didn't start on a clean Windows** ("VCRUNTIME140.dll was not found"). The C runtime is static again, and the build checks it ([#48](https://github.com/smodugno/MyTerm/pull/48)). Checked on Windows Server 2022 with `--self-check`.
- **macOS downloads were reported as "damaged".** The whole app is now signed ad hoc, so macOS shows its usual "can't be verified" prompt instead ([#54](https://github.com/smodugno/MyTerm/pull/54)).
- **Dictation and synthetic typing in RDP tabs** reached Windows consoles as a few stray letters. Checked live against Windows Server 2022 ([#46](https://github.com/smodugno/MyTerm/pull/46)).
- **SFTP on slow links** no longer fails with "Timeout" mid-transfer, and Cancel works on a stalled link. Uploads at an emulated 50 ms went from 6.4 to 22.3 MiB/s ([#55](https://github.com/smodugno/MyTerm/pull/55)).
- The built-in SSH engine refuses channels the server opens unless MyTerm asked for them ([#50](https://github.com/smodugno/MyTerm/pull/50)).
- The Files panel's ".." row, aligned columns and wrapping start-page text reached a download only in the 30 November preview ([80e4ddb](https://github.com/smodugno/MyTerm/commit/80e4ddb), [ef9d779](https://github.com/smodugno/MyTerm/commit/ef9d779)).
- A flaky CI test ([#59](https://github.com/smodugno/MyTerm/pull/59)).

**In review:** terminal links, a tab menu, logging settings, ZMODEM and remembered passwords.

## Not tested yet

Windows 10 and 11 desktops (only Windows Server), and the Linux packages by hand. SFTP over a real WAN link or from Windows. X11 from Windows or Linux clients. The SSH keys tab on Windows and on screen. Deploy against network devices. The macOS prompt on screen. Microsoft's Store certification.

Tried it? Tell us what worked in an [issue](https://github.com/smodugno/MyTerm/issues).
