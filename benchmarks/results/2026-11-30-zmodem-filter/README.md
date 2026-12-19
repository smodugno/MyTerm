# ZMODEM output filter on the parse path (XFER-101)

**Probe:** `cargo test --profile fast -p MyTerm-zmodem --test hot_path -- --ignored --nocapture`.
Each corpus (plain listing text ~0.85 MiB, colour-heavy output ~0.67 MiB, 1 MiB pseudo-random bytes with a ZDLE about
every 256 bytes) is fed 16 times in 64 KiB chunks into alacritty's VT parser and a 120x40 `Term`, with and without the
idle ZMODEM filter in front. Three alternating runs each; the median is shown.

**Host:** M1 Pro, macOS 26.6, `fast` profile, load average ~3 (another agent compiling).

| Input | Parser alone | Filter + parser | Difference |
|---|---|---|---|
| Plain text | 150.1 MiB/s | 148.3 MiB/s | -1.2 % |
| Colour-heavy | 120.4 MiB/s | 118.8 MiB/s | -1.3 % |
| Random bytes (worst case for the ZDLE search) | 39.2 MiB/s | 38.9 MiB/s | -0.8 % |

**Allocations:** none per chunk with the idle filter (counting-allocator test `the_idle_filter_allocates_nothing`, runs in CI).
**Conclusion:** within run-to-run noise on a loaded machine. Not measured: end-to-end PTY -> frame (needs TERM-002's
in-process harness), and transfer throughput over a real link (the lrzsz CI job prints the 50 MiB timings).
