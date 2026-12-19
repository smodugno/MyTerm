---
title: RDP and VNC: a built-in RDP tab by default, the system client when you choose
slug: rdp-and-vnc
publish: 2027-03-15
summary: RDP sessions open in a built-in MyTerm tab by default, with clipboard and certificate pinning. VNC, and RDP if you prefer, open in the system client.
---

People who manage servers rarely manage only Linux. MyTerm stores RDP and VNC sessions next to SSH ones. Since 2 December 2026 an RDP session opens **inside a MyTerm tab** by default, so a Mac needs no Microsoft app ([#93](https://github.com/smodugno/MyTerm/pull/93)). Your system's own client stays one setting away. This post describes the state at RC1, on 3 December 2026, plus the fixes that followed it.

## RDP in a tab, the default

The tab shows the remote desktop with the same identity strip and keyboard rules as an SSH pane ([first post](/news/rdp-in-a-tab)).

- The protocol is handled by [IronRDP](https://github.com/Devolutions/IronRDP) in a separate helper process per tab, so a misbehaving server costs one tab.
- MyTerm checks the server certificate itself. On first connect you see it and its SHA-256 fingerprint before anything is sent; it is then pinned, and a changed certificate is a hard stop.
- Windows signs in with Network Level Authentication (NLA). Servers without NLA, such as xrdp, work too: the first time, a card asks before a password is sent over TLS alone. The old Standard RDP Security is never offered ([#28](https://github.com/smodugno/MyTerm/pull/28)).
- The graphics pipeline that newer Windows and GNOME servers use is supported, with a fallback to legacy bitmap graphics. H.264 is not built.
- Text and files go both ways over the clipboard ([#74](https://github.com/smodugno/MyTerm/pull/74)); since RC1, large files show progress or say why they failed ([#103](https://github.com/smodugno/MyTerm/pull/103)).
- Two sessions to one host on different ports get separate tabs ([#100](https://github.com/smodugno/MyTerm/pull/100)). After RC1, the desktop also redraws after a resize ([#97](https://github.com/smodugno/MyTerm/pull/97)), and user names with spaces work ([#117](https://github.com/smodugno/MyTerm/pull/117)).

Tested by hand from macOS against Windows Server 2022, and in CI against xrdp, including resizes. Not there yet: drive and printer sharing, audio, multiple monitors, RD Gateway and auto-reconnect.

## The system client, when you choose it

**Settings → Remote desktop → RDP client** switches between Built-in and System app, and each session has its own **Open in**. A session through an SSH tunnel always uses the system client, because the tab can't use a tunnel yet. VNC always opens in the system viewer; there is no built-in VNC yet.

| | RDP | VNC |
|---|---|---|
| macOS | Windows App through a temporary `.rdp` file; FreeRDP from Homebrew if no Microsoft app is installed | Screen Sharing (`vnc://`) |
| Windows | `mstsc.exe` | TigerVNC, RealVNC, TightVNC or UltraVNC |
| Linux | Remmina or FreeRDP | `vncviewer` or Remmina |

If the system app is chosen but none is installed, a direct RDP session opens in the tab instead, with a note.

**No password is ever written or passed to the client.** The `.rdp` file holds only the address, user name and screen mode. It sits in a private folder (0700, the file 0600) and is deleted after launch ([86c81bb](https://github.com/smodugno/MyTerm/commit/86c81bb)). Production sessions need a second open. The launches on Windows and Linux are covered by unit tests of the generated arguments, not yet checked on real machines.

Tell us what works with your servers in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
