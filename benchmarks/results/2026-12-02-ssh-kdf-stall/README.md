# SSH: key-passphrase KDF vs. other tabs (F-PERF-4)

Date: 2026-12-02. Host: MacBook Pro M1 Pro (8 cores), macOS 26.6, debug test build (dependencies at opt-level 3).
Test: `cargo test -p MyTerm-ssh --test review_r1 f_perf_4 -- --nocapture` (in-process russh server, loopback).

Setup: one connection with an open shell on a 2-worker tokio runtime (the shape of the app's SSH runtime). Four
more connections sign in at the same time with an ed25519 key encrypted with bcrypt-pbkdf at 400 rounds. Meanwhile the
shell does an echo round trip every 10 ms; the number is the worst round's wall time minus the 10 ms pause.

| build | 4 sign-ins took | shell echo p100 | rounds | sign-ins |
|---|---|---|---|---|
| before (KDF inline on a runtime worker) | 6.0 s | 5.99 s | 2 | 2 of 4 hit the 5 s authentication timeout |
| after (blocking pool, at most 2 KDFs at once) | 5.0 s | 3.8 ms | 383 | 2 of 4 hit the 5 s authentication timeout (queue time counts against it) |
| after (blocking pool, at most 4 KDFs at once; shipped) | 3.1 s | 3.7 ms | 237 | 4 of 4 |

Single runs, not averaged. 400 rounds is an extreme key (`ssh-keygen -a 400`; the default is 16, our generator uses 24).

Not done: the "echo round trip on tab A while tab B downloads 1 GB" benchmark from the review (large data runs only in
CI); open.
