---
title: Files and the two-panel Commander
slug: files-and-commander
publish: 2026-12-21
summary: SFTP over the terminal's own connection, transfers that are verified before they count as done, and a two-panel Commander with Total Commander keys.
---

When you open an SSH tab in MyTerm, the Files dock next to it works over the same connection: no second sign-in and no second host-key question. This post covers how that works and what "done" means for a transfer.

## Files on the tab's own connection

The first version landed on 27 November 2026 and used the system OpenSSH's control socket ([6001002](https://github.com/smodugno/MyTerm/commit/6001002)). On 28 November it gained the built-in SSH engine as well, where SFTP opens as a new channel on the tab's connection ([588d0bf](https://github.com/smodugno/MyTerm/commit/588d0bf)). If that channel fails, only Files says so and offers Reconnect. The terminal keeps working.

Files also opens by itself now. Once an SSH tab's shell is up, MyTerm quietly tries SFTP. On a Linux or Unix server the dock opens on your home folder. On a switch, router or firewall without SFTP it stays closed, with no error. If you open it by hand there, it says "This device has no SFTP". View > "Open Files automatically" turns this off.

The dock is bound to an explicit host and identity. It never guesses where you are from the prompt text.

## What a finished transfer means

A transfer is reported as finished only after it has been checked ([b58a6f4](https://github.com/smodugno/MyTerm/commit/b58a6f4), [f7290fc](https://github.com/smodugno/MyTerm/commit/f7290fc)):

1. The data goes to a new, random, hidden temporary file next to the target. An existing file is never written to.
2. Size and modification time are checked. SHA-256 verification is on by default: it runs `sha256sum` or `shasum` through the same connection, with the path on stdin and never on the command line.
3. Only then does the file move into place. A new name can't overwrite a file that appeared in the meantime, and a replacement keeps the old file's permissions.

If the target exists, a card names the host and full path with the size and date on both sides. It offers Skip, Rename, Newer only and Overwrite, with "apply to all" for the batch ([101c56d](https://github.com/smodugno/MyTerm/commit/101c56d)). Folders copy with everything inside, links are never followed, and the walk stops at 100,000 items or 64 levels and says so ([170bbf8](https://github.com/smodugno/MyTerm/commit/170bbf8)).

## The Commander

On 28 November, Tools > "Open in Commander" arrived ([f6e63d2](https://github.com/smodugno/MyTerm/commit/f6e63d2)). It opens a tab with this computer on the left and the server on the right, over the SSH tab's existing connection. The keys are the Total Commander ones: Tab switches panel, F5 copies, F6 moves, F7 makes a folder, F8 deletes and F2 renames. You can also drag files between panels.

Every copy, move and delete shows a card that names both sides, and on production it needs a second press. A move removes each original only after its copy has been verified. A local delete goes to the Trash on macOS 15 and later, and on Linux when `gio` is installed. Elsewhere the card says the delete is permanent. Files and the Commander share one transfer queue, and each takes its environment from its own pane ([01089ff](https://github.com/smodugno/MyTerm/commit/01089ff)).

## Limits

As of 28 November 2026, SFTP on Windows needs the built-in engine, and nobody has checked the Commander by eye on Windows or Linux yet. The transfer features are marked partial (SFTP-001, SFTP-005 and XFER-002 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)).
