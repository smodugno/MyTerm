# Saving sessions.toml at 10,000 sessions, before and after durable writes (F-SEC-1)

**Probe:** `cargo test -p MyTerm-sessions --release --lib -- --ignored --nocapture save_cost` (test
`save_cost_at_10k_sessions`). A store of 10,000 generated sessions in 280 folders (1.2 MB of TOML), then 10 single
`update` calls; each call serialises and writes the whole file. Median and maximum of the 10 are shown. Before = the
same test on `origin/main` at bebc9ec.

**Host:** M1 Pro, APFS, macOS 26.6, `release` profile, one run each, another agent compiling at the same time.

| | Median | Max | What a save does |
|---|---|---|---|
| Before | 7.9 ms | 8.4 ms | serialise, write a fixed temp name (no fsync), copy the old file to `.bak`, rename |
| After | 20.0 ms | 22.7 ms | lock, read back + hash (change check), serialise, write a unique 0600 temp + fsync, hard-link `.bak`, rename, fsync the folder |

**Conclusion:** durability costs about 12 ms per save at 10,000 sessions on this Mac, mostly the two `F_FULLFSYNC`s.
Still under the 50 ms main-thread budget, but it is on the UI thread; F-PERF-5 (one background writer that coalesces
saves) is the follow-up that takes it off. Not measured: Windows, Linux, a USB stick (portable mode), a network home
folder.
