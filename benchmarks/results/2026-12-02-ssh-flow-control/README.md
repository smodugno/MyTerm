# SSH: consumer-driven flow control (F-COR-1) before/after

Date: 2026-12-02. Host: MacBook Pro M1 Pro (8 cores), macOS 26.6, debug test build (dependencies at opt-level 3,
the engine crate unoptimized). Test: `cargo test -p MyTerm-ssh --test flow_bench -- --ignored --nocapture
--test-threads=1` (in-process russh server on loopback, 2-worker tokio runtime like the app's SSH runtime; system
`/usr/libexec/sftp-server` for SFTP). 64 MiB per throughput run.

"receipt" = russh's upstream window handling (re-opened when data arrives; the engine's 16 MiB per-channel cap is the
only bound), selected in the same build with the test-only `test_receipt_window` knob. "consumer" = the shipped
consumer-driven window (vendored russh patch + engine credits). Same binary, same machine, one run each (exec and
SFTP: median of 3 transfers).

| mode | exec MiB/s | SFTP download MiB/s | shell echo p50 / p99 while another channel floods | RSS growth, 128 MiB flood paused 3 s | paused flood channel after 3 s |
|---|---|---|---|---|---|
| receipt (upstream) | 92 | 189 | 3.42 ms / 3.94 ms | 15 MiB | **closed**: `Overflow { cap: 16 MiB }` |
| consumer (F-COR-1) | 93 | 190 | 3.48 ms / 3.98 ms | 0 MiB (below `ps` resolution of what the allocator returns) | open, 2052 KiB queued, server sent exactly 2048 KiB (one window) |

Reading: throughput and echo latency are unchanged within single-run noise; the paused channel is no longer cut, and
the memory it holds drops from "up to the 16 MiB cap" to one 2 MiB window.

Not measured here: a release build; a real OpenSSH server (`crates/ssh/tests/fixtures.rs` has a 256 MiB paused-flood
test against the Docker OpenSSH fixtures; it runs only by hand, not in CI); WAN latency (F-PERF-6 netem numbers are still open); the "1 GB download on tab B" variant (large data
runs only in CI).
