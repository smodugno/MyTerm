---
title: SSH proxies, one command on many hosts, and SCP for network devices
slug: ssh-proxies-run-on-many-hosts-and-scp
publish: 2026-11-29
kind: announcement
summary: SSH through SOCKS5, HTTP and proxy commands, one command on many hosts with a canary first, and SCP for devices without SFTP. All first previews.
---

Everything below is merged into the main branch and goes into the next preview build, unless marked otherwise. New features are first slices, marked partial.

## Added

### SSH through a proxy

A saved SSH session can go through a SOCKS5 proxy, an HTTP CONNECT proxy or a proxy command, such as a cloud session manager (`aws ssm start-session --target %h`). Set it under **Network → Proxy** in the session editor ([#38](https://github.com/smodugno/MyTerm/pull/38)).

- It also works in front of jump hosts.
- A proxy command is a list of arguments, never a shell line.
- A proxy password comes only from a named password credential whose host list includes the proxy, and needs the built-in SSH engine.
- A session with invalid proxy settings doesn't open; it never falls back to a direct connection.
- With the system OpenSSH engine, proxy commands are refused on Windows for now.

### Run one command on many hosts

**Tools → Run command on hosts…** takes the hosts selected in the sidebar ([#40](https://github.com/smodugno/MyTerm/pull/40)).

- **Preview** lists every host with its environment, address, jump chain and how it will sign in.
- A canary host runs first; you read its result, then press Continue.
- PROD hosts, and hosts without an environment, each need a tick and get their own canary.
- An audit record is written before anything is sent.
- Results are grouped by identical output and can be exported as TSV or JSON.

Built-in engine only; no multi-line commands yet.

### SCP when a device has no SFTP

Routers, switches and appliances often refuse SFTP. The Files panel now switches to **SCP mode**: type a path, then **Download** or **Upload files…**, over the terminal's own connection ([#41](https://github.com/smodugno/MyTerm/pull/41)).

- With checksums on, both directions are checked with SHA-256.
- Replacing an existing file asks first: SCP can't write to a temporary name.
- Single files only; no folders yet.

### Smaller additions

- tmux, vim and neovim can copy to your clipboard (OSC 52), only right after you typed in that pane and up to 1 MB. ⌘-click (Ctrl-click on Windows and Linux) opens web addresses ([#34](https://github.com/smodugno/MyTerm/pull/34)).
- The built-in SSH engine offers post-quantum ML-KEM key exchange first ([#37](https://github.com/smodugno/MyTerm/pull/37)).
- The site has a [roadmap](/roadmap) page ([#42](https://github.com/smodugno/MyTerm/pull/42)).

## Fixed

- The Connect box takes `rdp://` and `vnc://` addresses; closing a tab with live RDP names the session instead of "0 live sessions" ([#32](https://github.com/smodugno/MyTerm/pull/32)).
- The fix for invisible white text in the High contrast theme is merged ([#30](https://github.com/smodugno/MyTerm/pull/30)).
- A library update for a security advisory in curve25519-dalek; our builds didn't use the affected code ([#36](https://github.com/smodugno/MyTerm/pull/36)).
- The [privacy](/privacy) page now names Cloudflare Web Analytics, which sets no cookies ([#35](https://github.com/smodugno/MyTerm/pull/35), [#39](https://github.com/smodugno/MyTerm/pull/39)).
- **RDP copy-and-paste preview (still in review, not merged yet):** copying several files in the remote session put only the first one on the Mac clipboard, so Finder pasted one file. Now every file goes on the clipboard, and a short write is reported as an error. Found in a live test against Windows Server 2022 ([a0cfb84](https://github.com/smodugno/MyTerm/commit/a0cfb84)).

## Not tested yet

macOS and Windows test runs on GitHub are skipped for now; these changes passed only the Linux run. Proxies, SCP and Run on hosts were not tried by hand on Windows or Linux, and their new screens were not checked in the running app. SCP has not met a real network device, and SCP through the system OpenSSH engine has not been tested end to end.

Tried it? Tell us what worked in an [issue](https://github.com/smodugno/MyTerm/issues).
