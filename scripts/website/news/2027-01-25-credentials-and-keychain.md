---
title: Credentials live in the OS keychain, nowhere else
slug: credentials-and-keychain
publish: 2027-01-25
summary: Named credentials stored only in Keychain, Credential Manager or Secret Service, strict rules for when a stored password is sent, and password-manager CLIs.
---

A terminal that saves passwords has to answer two questions: where they are kept, and when they are allowed to leave. MyTerm's answers landed on 27 November 2026.

## Where: the OS secret store, with no fallback

The vault crate ([033d0b0](https://github.com/smodugno/MyTerm/commit/033d0b0)) stores secrets in the macOS Keychain (as items that don't sync), the Windows Credential Manager or the Linux Secret Service. There is no file fallback on any OS. If no secret service is running on a Linux desktop, MyTerm says the store is unavailable and stores nothing, instead of writing a file. In memory, a secret is zeroed when dropped and redacted in debug output. The decision is written up in [ADR-0003](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0003-vault-keychain.md).

A credential has a name, a login and a **host scope**: the hosts it may be used for. The scope is stored inside the keychain record itself; the plain settings file only keeps an index of names. The Credentials tab adds, changes and deletes credentials and counts how many sessions use each one. Secrets are typed into masked fields that are cleared right after use and never shown again ([7285d3c](https://github.com/smodugno/MyTerm/commit/7285d3c)). In the session editor, "Sign in with" picks SSH keys and agent or a named credential.

## When: stored passwords at sign-in

On tabs that use the built-in SSH engine, a stored password is sent for you only if all of these hold ([c767083](https://github.com/smodugno/MyTerm/commit/c767083)):

- it is the target host's own password prompt, never a jump host's and never a keyboard-interactive question;
- the host, port and user match the credential's scope;
- the host key is already known, so the first connection to a new key never gets a stored password;
- it hasn't been sent on this connection yet.

If the server rejects it, the credential is marked as rejected and never sent again. You get the normal password card with a note that the stored password for that credential was refused. Credentials marked "Confirm before use" ask inside the pane first.

## Password managers

A credential can also point at 1Password (an `op://` reference), Bitwarden (an item id, with an existing `bw unlock` session) or KeePassXC (a `.kdbx` file and entry). MyTerm never asks for a password manager's master password. KeePassXC's database password goes only to `keepassxc-cli` on its standard input ([b6ad532](https://github.com/smodugno/MyTerm/commit/b6ad532)).

The vendor CLI is treated as something that could be swapped under you ([b823ba1](https://github.com/smodugno/MyTerm/commit/b823ba1)). Its file and folders must belong to you or root and must not be writable by others. Its identity is pinned and shown to you once for confirmation, and any change blocks the next run. It runs with a minimal environment, off the UI thread, with a timeout. Secrets are fetched only when needed, never cached, and a failure never falls back to another secret. The Test button says only "OK, a secret was received".

## Honest status

As of 28 November 2026: password-manager credentials are not used at sign-in yet, and the app says so. They have not been tried against the real CLIs, and they are switched off on Windows. The Windows and Linux secret stores are compiled in CI but have not been checked on a real desktop yet. See VAULT-001, VAULT-101 and VAULT-102 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
