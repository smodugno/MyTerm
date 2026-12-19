# Plain session-log converter with soft wraps (BUG-049)

**Probe:** `cargo test --profile fast -p MyTerm-sessionlog --lib plain_throughput -- --ignored --nocapture`
(`crates/sessionlog/src/plain.rs`, module `throughput`). It feeds three 32 MiB corpora to `PlainText` in 64 KiB
chunks (the PTY read size) at a width of 120 columns and counts the text emitted. Each figure is the median of 3 runs; "after" gives the medians of two sessions (before and after the final clippy edits).

**Where this runs:** on the log's writer thread (`MyTerm-log-write`), never on the PTY / SSH read path: the I/O thread
only appends each chunk to the bounded queue (`Tap::observe`, unchanged apart from one relaxed atomic load for the
pane width; `tests/tap_alloc.rs` still shows it allocates nothing in steady state). The converter has to keep up with
output, or the queue overflows into a reported `Overflow` failure (`QUEUE_CAP`).

**Host:** M1 Pro, macOS 26.6, `fast` profile, other builds running (load average 5–6).

| Corpus | Before (one unbounded row, 853a754) | After (rows of the pane width) |
|---|---|---|
| Plain text lines, 32 MiB | 215 MiB/s | **235 – 249 MiB/s** |
| Colour `ls` lines (an escape every ~10 bytes), 32 MiB | 235 MiB/s | **289 – 305 MiB/s** |
| 300-character lines (wrapped at 120) + readline " \r" redraws, 32 MiB | 220 MiB/s | **235 – 247 MiB/s** |

The first version of the row model measured 93 / 126 / 94 MiB/s (a cell-width lookup and two divisions per byte, a
general emit loop). Two fast paths brought it above the old converter: a printable ASCII byte appended inside a row
is pushed directly, and a line without tabs, double-width or combining characters is emitted as a slice of its
cells. Steady state allocates nothing (the cell, row-flag and output buffers keep their capacity across lines).

**Not measured:** end-to-end logging throughput with the file writes, and Linux / Windows hosts.
