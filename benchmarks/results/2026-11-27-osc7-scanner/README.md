# OSC 7 scanner on the PTY hot path (TERM-011)

**Probe:** `cargo test --profile fast -p MyTerm-terminal osc7_scanner_throughput -- --ignored --nocapture`.
It feeds 64 KiB chunks, the same size the PTY reader uses. 

**Host:** M1 Pro, macOS 26.6, `fast` profile, load average ~6. Each figure is the median of 3 runs.

| Input | Byte search | Throughput |
|---|---|---|
| Plain listing text, 53 MiB | iterator `position` (first version) | 2.1 GiB/s |
| Plain listing text, 53 MiB | 16-byte linear check, then SIMD `memchr` | **32.8 GiB/s** |
| Colour-heavy output, 39 MiB (an escape every ~12 bytes) | iterator `position` (first version, single run) | 1.99 GiB/s |
| Colour-heavy output, 39 MiB | `memchr` only | 0.92 GiB/s |
| Colour-heavy output, 39 MiB | 16-byte linear check, then SIMD `memchr` (kept) | **1.65 GiB/s** |

**Allocations:** none on plain output (the existing test `scanner_reuses_one_bounded_buffer`).
**Conclusion (scope-limited, PTY_TAP R1 M6):** this measures the scanner alone, outside CI, on the `fast` profile. It shows that the memchr fast path removes the scanner's own cost on plain output. Any claim about end-to-end PTY → frame overhead stays **proposed** until an in-process benchmark runs in the CI perf harness (TERM-002). A flood of OSC 7 reports is addressed separately (bounded, coalesced reports).
**Not measured:** end-to-end time from PTY to frame, with and without the tap. That needs an in-process render benchmark (TERM-002).
