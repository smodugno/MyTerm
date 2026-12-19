---
title: Session logging that fails loudly
slug: session-logging
publish: 2027-03-08
summary: Per-pane logs with plain or raw output, timestamps, safe file names and rotation, a LOG plate on the strip, and an optional input lock if writing fails.
---

A session log is only useful if you can trust that it is complete. The worst log is the one that quietly stopped an hour ago. MyTerm's session logging landed on 28 November 2026 ([8084000](https://github.com/smodugno/MyTerm/commit/8084000) for the logging engine, [9d4ab3d](https://github.com/smodugno/MyTerm/commit/9d4ab3d) for the app), and it is built around not failing silently.

## Turning it on

Pane > "Start or stop logging" (also in the command palette) logs one pane. Settings > Logging turns it on for every new pane. It is off by default. Logging works for local shells on macOS and Linux, and for SSH, Telnet and serial sessions.

The settings:

- **Folder:** by default the `logs` folder in MyTerm's data folder.
- **File name template:** `{folder}/{session}_{date}_{time}.log`, also with `{host}`, `{user}` and `{pid}`. Characters the OS can't use become `_`, Windows reserved names are replaced, non-ASCII is kept, and no template can point outside the log folder ([f36583c](https://github.com/smodugno/MyTerm/commit/f36583c) tightened that rule for Windows).
- **Plain or Raw.** Plain is the text as you saw it, with escape sequences removed and carriage returns and backspaces applied. Raw is every byte.
- **Timestamps** per line in ISO 8601, local time or UTC.
- **Rotation** to a new file after 10 MB, 100 MB or 1 GB, always at the end of a line, never in the middle.

## What is logged, and what isn't

Only what the pane **receives** is logged. There is no input path at all, so a password typed at a prompt that doesn't echo it never reaches the log. A test checks exactly that with a password typed at an `stty -echo` prompt. Log files are created private (0600, folders 0700) and never written through a symbolic link. Demo mode never logs.

## Failing loudly

While logging, the identity strip shows **LOG**. If writing fails because the disk is full, permission is denied, the folder was removed or the disk can't keep up, the strip switches to **LOG FAILED** with Retry and Stop, and a warning appears that stays until you dismiss it.

For audited work there is "Lock input if logging fails". With it on, nothing you type or paste reaches the session until logging works again or you stop it, so you can't keep working on a host while the log has a gap.

The terminal never waits for the disk. The session hands output to a bounded 8 MiB queue, and a separate thread writes it. If the disk stalls so badly that the queue fills, that is reported as a failure too. A counting-allocator test checks that logging allocates nothing per chunk once it is running.

## Not done yet

As of 28 November 2026, local shells on Windows can't be logged yet; the command says so. Logging has not been checked at runtime on Windows or Linux, a real full disk was not tested (only an injected error), and there is no performance benchmark under heavy output yet. Forcing logging on production panes exists in code, but no policy file exists yet to turn it on. Status: TERM-014 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
