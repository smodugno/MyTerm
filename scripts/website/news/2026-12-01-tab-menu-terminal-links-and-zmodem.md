---
title: A tab menu, terminal links, ZMODEM and per-session logging
slug: tab-menu-terminal-links-and-zmodem
publish: 2026-12-01
kind: announcement
summary: A tab menu with Disconnect, terminal links that show their real address, ZMODEM, per-session logging, remembered SSH passwords and a known_hosts fix.
---

All of this landed in main on 1 December 2026. New features are first slices, marked partial. All of it is in the [preview build f1fe4e2 of 1 December](https://github.com/smodugno/MyTerm/releases/tag/preview-f1fe4e2).

## Added

### A menu on every tab

Right-click a tab or press Shift+F10 on it ([#57](https://github.com/smodugno/MyTerm/pull/57)):

- **Duplicate**, **Rename** (⌘⇧R on macOS, Ctrl+Shift+F2 elsewhere), **Edit session**, **Open Files**, **Split right**, **Copy SSH command**.
- **Disconnect** ends the connection but keeps the tab and its output. Only R or the Reconnect button connects again.
- **Close other tabs**, or those to the left or right. PROD hosts are always named.
- Drag tabs to reorder them, or use Move tab left and right.

### Terminal links and command marks

OSC 8 links (`ls --hyperlink`, `gcc`, `git`) show their real address before anything opens ([#53](https://github.com/smodugno/MyTerm/pull/53)). Web links open with ⌘-click or Ctrl-click; ssh, mailto and rdp links ask first; javascript and data links never open. With OSC 133 marks from the shell you get prompt jumps, a marker on failed commands and **Copy last command output** ([shell setup](https://github.com/smodugno/MyTerm/blob/main/docs/user/LINKS_AND_PROMPTS.md)).

### Logging, ZMODEM and passwords

- The session editor has a **Logging** tab: log automatically or never, folder, file name with a live preview, append or a new file, plain text or raw bytes, timestamps. Typed input is never logged. **Edit → Save output to file** or **as HTML** saves the scrollback ([#58](https://github.com/smodugno/MyTerm/pull/58)).
- Run `sz` or `rz` on a server, switch or serial console, and the pane offers to receive or send files through the terminal itself ([#60](https://github.com/smodugno/MyTerm/pull/60)). Received files never replace existing ones.
- With the default system ssh on macOS and Linux, a password question shows a card with **Remember this password**, never ticked by default ([#25](https://github.com/smodugno/MyTerm/pull/25)). As in MobaXterm, the saved session then signs in by itself, but only to a host already in known_hosts.

### X11 and the website

- X11 uses a running XQuartz right after you install it, without logging out, and offers **Start XQuartz**. Pane notes no longer cover the terminal ([#62](https://github.com/smodugno/MyTerm/pull/62)).
- The website has [Articles](/articles/), guides under [Docs](/docs/guides/), and a [Compare](/alternatives) page with 12 tools, including mRemoteNG, Remmina, WindTerm and electerm ([#64](https://github.com/smodugno/MyTerm/pull/64), [#68](https://github.com/smodugno/MyTerm/pull/68)). The language menu's name now contains its visible text, which Lighthouse had flagged ([#65](https://github.com/smodugno/MyTerm/pull/65)).

## Fixed

- **Windows: a connection opened while MyTerm saved known_hosts could fail.** Writers now lock a separate file and swap in a new known_hosts in one step, and an unreadable known_hosts stops the connection instead of counting as "no hosts known" ([#67](https://github.com/smodugno/MyTerm/pull/67)). Windows CI found it.
- The session editor scrolls again, text fields take a click anywhere in their box, and the palette's "Edit selected session" works ([#57](https://github.com/smodugno/MyTerm/pull/57)).
- Saved output never contains the hidden command marks ([03be1dc](https://github.com/smodugno/MyTerm/commit/03be1dc)).

## Not tested yet

Seen on screen on macOS: terminal links, the tab menu, Rename and Disconnect from it, and closing tabs to the left or right. Not seen on screen yet: dragging tabs, ⌘⇧R, the Logging tab, Save output, the X11 note bar, the ZMODEM card and the remember-password card. Not tested: Windows and Linux desktops, ZMODEM over real Telnet, Disconnect against a real host, remembered passwords with the Windows system ssh (unchanged, it still asks in the terminal).

Tried it? Tell us what worked in an [issue](https://github.com/smodugno/MyTerm/issues).
