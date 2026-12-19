---
title: SSH tunnels that clean up after themselves
slug: ssh-tunnels
publish: 2027-02-01
summary: Saved local, remote and SOCKS forwards with live state, loopback by default, no preselected carrier host, and no orphaned ssh processes after a crash.
---

Tunnels are the feature people set up once and then forget, until a port is suddenly busy or an old `ssh -N` is still running from last week. MyTerm's tunnel manager landed on 27 November 2026, as an engine first ([387de43](https://github.com/smodugno/MyTerm/commit/387de43)) and then as a tab ([d2030d9](https://github.com/smodugno/MyTerm/commit/d2030d9)).

## What you can set up

Open the Tunnels tab from the command bar or the command palette. A tunnel is a saved local (`-L`), remote (`-R`) or dynamic SOCKS (`-D`) forward through an SSH server. You choose the server by searching your saved sessions, which shows each one's environment, or by typing `user@host`. Nothing is preselected, so a tunnel never quietly rides on a production host ([737b696](https://github.com/smodugno/MyTerm/commit/737b696)). Tunnels can be put in groups.

Each tunnel shows its live state: up, reconnecting, or failed with the reason. Web targets get an "Open in browser" button. Tunnels keep running when you close the tab, because the runner doesn't belong to the tab.

## Defaults that protect you

- **Loopback by default.** Binding a listener to the LAN needs explicit consent and is reported as a risk.
- **Conflicts are found before start.** Duplicate listen addresses are flagged, and a busy local port fails at once with a plain message such as "port 8080 on 127.0.0.1 is already in use".
- **Autostart never uses a PROD carrier.**
- **No secrets in the file.** `tunnels.toml` holds no passwords and is written atomically, with a backup copy.

## How it runs

The engine runs your system `ssh -N` with structured arguments (never a shell string), with `ExitOnForwardFailure`, `BatchMode` and keepalives. If the connection drops, it reconnects with a bounded backoff of at most 60 seconds. Stopping a tunnel stops ssh together with its whole process group. Each tunnel also has a private control socket, so if MyTerm itself crashes, leftover ssh processes can still be found and closed through it.

The tab was checked against a lab VM on 27 November: the forward came up, the remote SSH banner was read through it, and after Stop no ssh process was left.

## Fixes from a real server

A lab test against a real server turned up three rough edges, fixed on 28 November ([f567c48](https://github.com/smodugno/MyTerm/commit/f567c48)). Typing `user@host` as the carrier now works without an extra click. The tunnel type labels no longer overflow the form. And the error for an untrusted host key now says what to do about it.

## Limits

As of 28 November 2026, tunnels sign in with keys or the agent only. A tunnel that needs a password isn't supported yet. On Windows the runner works without the control socket, and that path has not been verified on a real machine. RDP and VNC sessions can already use this engine for their "via SSH" option, which a later post covers. The design is recorded in [ADR-0005](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0005-tunnels-openssh-runner.md), and the status is TUN-001 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
