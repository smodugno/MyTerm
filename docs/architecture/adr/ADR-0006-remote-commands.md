# ADR-0006: Remote commands are constants; data travels out of band

Status: accepted (2026-11-27). Context: design review PTY_TAP_AND_FILES_R1, B2 and Q&A.

## Context
ENGINEERING_RULES §5 says "structured process args only (never shell-interpolate)". Locally that is `Command::arg`. Remotely
it can't be: SSH `exec` carries one string, and the server hands it to the user's **login shell**, which may be bash,
zsh, dash, busybox sh, fish, tcsh or something else. No single quoting scheme is data-safe in all of them: POSIX
single quotes are broken by fish (`\'` inside single quotes) and csh (`!`, newlines). A directory name chosen by
another user then becomes code (B2).

## Decision
Every command MyTerm runs on a remote host is a **compile-time constant** that contains no `'`, `\`, `!` or newline
inside its quotes, so every common shell passes it through unchanged. Untrusted data (paths, names) never appears in
the command string. It travels:
1. on **stdin** when the command doesn't need the terminal (checksums: `HASH_SCRIPT`), or
2. as a separate word in an **inert alphabet** (base64 `[A-Za-z0-9+/=]`), decoded by `sh` inside the constant
   (Open terminal here: `TERMINAL_HERE_SCRIPT`).

Each such constant has a unit test asserting the forbidden characters are absent, and each data path has a test that
runs hostile names through every login shell installed on the test machine.

## Consequences
- `posix_quote` was removed; new remote features must use one of the two channels above.
- Requires `sh` and (for 2) `base64` on the server; both are in POSIX/busybox/coreutils. Servers without a shell
  (SFTP-only accounts) get a clear message or a fallback ("size verified"), never a degraded quoting path.
- Not verified here: fish and busybox (not installed on the dev host); Linux CI covers sh/bash/dash.
