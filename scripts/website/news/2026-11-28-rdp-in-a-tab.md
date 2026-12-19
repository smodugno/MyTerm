---
title: RDP in a tab: the first experimental build
slug: rdp-in-a-tab
publish: 2026-11-28
kind: announcement
summary: MyTerm can now show a Windows desktop in its own tab, next to your SSH sessions. Experimental and off by default: how it works and what is missing.
---

Until now an RDP session opened your system's own client (Windows App on macOS, `mstsc` on Windows, FreeRDP or Remmina on Linux). That stays the default. New is a second way: the remote desktop opens **inside a MyTerm tab**, with the same identity strip and keyboard rules as every SSH pane.

It is experimental. Turn it on in **Settings → Remote desktop → "Open RDP sessions in a tab"**, or per session with **"Open in: MyTerm tab"** in the session editor.

## How it works

The RDP protocol is handled by [IronRDP](https://github.com/Devolutions/IronRDP), an open-source Rust implementation, running in a **separate helper process for each tab** ([9c6d93e](https://github.com/smodugno/MyTerm/commit/9c6d93e), [13243c1](https://github.com/smodugno/MyTerm/commit/13243c1)). A server that crashes the helper costs you that one tab, nothing else. The app treats everything the helper reports as untrusted, and the helper exits when MyTerm goes away.

Only changed parts of the desktop are redrawn, nothing while the tab is hidden, and the remote desktop follows the window size when the server allows it. Click into it to give it the keyboard; ⌘; (macOS) or Ctrl+Shift+Space gives it back. **Ctrl+Alt+Del** and **Disconnect** sit in the strip.

## Certificates first, password second

This is the part we cared about most.

- MyTerm checks the server's certificate itself, with the same verifier the FTPS client uses. On the first connection you see the certificate, its SHA-256 fingerprint and why it isn't trusted, and **nothing has been sent yet**. You trust it for that host and port, and it is pinned. If the certificate later changes, that is a hard stop, even if the new one is signed by a trusted authority.
- **The password is read only after the certificate has been accepted**, once per connection, and only inside Network Level Authentication (NLA).
- NLA is required by default. A session can explicitly allow TLS without NLA, and then **no password is sent at all**; you sign in on the Windows logon screen instead. The old "Standard RDP Security" mode is never offered.
- **"Remember this password in the keychain"** is off by default. When you tick it, the password is stored only after a successful NLA sign-in, as a named credential for that host only. If the server later rejects a saved password, MyTerm asks you again; it never retries on its own, so one stale password can't lock an account.
- A production session needs a second press on Connect.

Two rounds of security fixes went in before it landed ([a958f58](https://github.com/smodugno/MyTerm/commit/a958f58), [7794d4e](https://github.com/smodugno/MyTerm/commit/7794d4e)): bytes sent in the clear before encryption starts are refused, and a password can only reach the connection that asked for it.

## What was tested

- In CI on every change: against a real **xrdp** server on Linux, plus fake servers that try to downgrade the security level.
- By hand on 28 November 2026: from macOS to a **Windows Server 2022** machine over NLA. Certificate card, desktop, mouse, keyboard, resizing, Ctrl+Alt+Del and Disconnect worked. Two keyboard bugs turned up and are being fixed: text typed without a physical key (dictation, some auto-type tools) arrived as the wrong letter, and one key in a fast burst was lost.
- Not tested yet: the tab on Windows and Linux desktops, and the frame cost on a busy desktop.

## Not there yet

Clipboard, drive and printer sharing, audio, multiple monitors, RD Gateway, auto-reconnect, and RDP through an SSH tunnel in the tab (a tunnelled session opens in the system client for now). The `.deb`, `.rpm`, AppImage and `.msi` packages get the helper next; until then they offer the system client.

Tried it? Tell us what worked in an [issue](https://github.com/smodugno/MyTerm/issues).
