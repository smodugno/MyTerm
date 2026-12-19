# Notices under a flood: edge-triggered, no queue (TERM-002, notice path)

**Probe:** `cargo test --profile fast -p MyTerm-terminal --test notice_flood -- --ignored --nocapture`
(`crates/terminal/tests/notice_flood.rs`, test `measure`). A real stream `Session` (120×40, scrollback full) is fed
from memory, one `read` per 4 KiB chunk, with nothing allocated by the feeding side. A counting allocator covers every
thread of the test program: "heap growth" is bytes allocated and not freed over the run, so a queue that nobody drains
shows up in it.

- **A** `yes` into a tab nobody draws: 16,384 chunks (64 MiB of `y\r\n`), nothing is taken by the "UI".
- **B** titles into a tab nobody draws: 100,000 OSC 2 titles, each followed by a BEL, in 1,000 chunks.
- **C** `yes` into a drawn tab: 65,536 chunks (256 MiB) while a "UI" thread takes a frame (reads the whole screen)
  and sleeps 8.3 ms, as a 120 Hz display would allow.

**Before** is `main` at 00d19e5 with the same probe; its consumer was an unbounded channel, as in
`apps/desktop/src/terminal_view.rs` there (`std::sync::mpsc` in the probe, `futures::channel::mpsc` in the app).
**After** is this change: the consumer is `NoticeInbox`, and the "UI" of C calls `Session::take_damage` before it
reads the screen.

**Host:** M1 Pro, macOS 26.6, rustc 1.100.0, `fast` profile, other builds running (load average 6 to 9). Five runs
each; counts were the same in every run, ranges are given where they varied.

| | Before (00d19e5) | After |
|---|---|---|
| A: notices sent for 16,384 chunks | 16,384 | **1** |
| A: heap growth while nobody drains | 528,208 bytes (grows with the output) | **208 to 368 bytes** |
| A: allocations during the run | 531 | **3 to 5** |
| B: notices sent for 100,000 titles + 100,000 bells | 201,000 | **3** (title, bell, output) |
| B: heap growth while nobody drains | 8,884,160 bytes | **184 bytes** |
| B: allocations during the run | 306,486 | 300,002 |
| C: notices sent for 65,536 chunks | 65,536 (414 to 476 frames taken) | **411 to 432** (one per frame taken) |
| A / C: throughput of this probe | 48 to 53 / 45 to 52 MiB/s | 51 to 54 / 48 to 52 MiB/s |

Notes:

- Throughput here is bounded by the probe's hand-over of 4 KiB chunks between two threads, not by the parser; it only
  shows that the notice path didn't get slower.
- The 300,002 allocations left in B are the terminal engine's own (three per OSC title, at the OSC boundary, freed at
  once); the queue's 6,484 are gone. Not changed here.
- The asserted versions of A and B (`output_into_a_tab_that_is_not_drawn_is_one_notice_and_no_memory`,
  `title_bell_and_clipboard_floods_are_one_notice_each_and_no_memory`) allow 16 KiB of heap growth.

**Not measured:** UI wake-ups, frame times and input latency in the running app (the budget rows "Idle",
"Input-to-present while another tab floods `yes`", "Ctrl-C under flood" and "Frame build+submit under streaming"),
local PTY sessions (the probe uses the stream path; both go through the same listener), Linux and Windows hosts.
`mxbench throughput` was not run: it has to run inside the app's window.
