# ADR-0002: First working build (v0.1, macOS): GPUI shell + interim `alacritty_terminal` engine

Status: **Accepted for v0.1** (owner asked for a first working macOS version, 2026-11-27) · does not close the M02 bake-off

## Decision
- **UI:** GPUI pinned to Zed rev `46375fbf…` with `runtime_shaders` (no Metal Toolchain needed). This is the native-stack candidate the bake-off already ranks
  first; the v0.1 app *is* the prototype for gates 3 (screen reader), 4 (IME), 7 (latency, idle, no-GPU) and 8 (design spike).
- **Engine:** `alacritty_terminal` 0.26 behind our own `MyTerm-terminal` interface (`Session`, `Snapshot`), because it's a complete, well-tested VT
  implementation with a PTY event loop for macOS/Linux/Windows. ADR-0001's compact grid replaces it behind the same interface before v1.0.
- **SSH in v0.1:** quick connect launches the **system OpenSSH** client with structured arguments (`--` before the destination, validated user/host,
  first pasted line only, no `-o`), and the identity strip says "system OpenSSH (reported)". The russh transport, auth broker and Files panel come in M06/M08.

## Known gaps vs budget/spec (accepted for v0.1, tracked)
- Scrollback memory: 10k lines ≈ 28 MiB per 120-column tab (budget row 19 needs ADR-0001's grid).
- Rendering uses GPUI text shaping per line (cached by GPUI) rather than our own glyph-atlas renderer; latency/idle not yet measured against the budget.
- Wide CJK glyphs may misalign (shaping forces cell width). IME pre-edit isn't wired (gate 4). No screen-reader support yet (gate 3).
- No settings UI, saved sessions, splits, scrollback search, logging or Files panel yet.
- Windows/Linux builds of the app aren't attempted yet (the terminal crate builds and is tested on Linux CI).

## Consequences
The UI never touches `alacritty_terminal` types, so swapping engines is local to `crates/terminal`. Every v0.1 feature is recorded as `partial` in features.toml.
