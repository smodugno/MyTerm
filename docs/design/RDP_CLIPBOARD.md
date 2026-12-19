# RDP tab: clipboard for text and files (PROTO-003 follow-up) — design proposal

Status: **text implemented** (2026-11-29) after review RDP_CLIPBOARD_R1 (go with changes); **files implemented** the same day per R1 B1–B5, B8–B12 (folders not yet; hard-link finishing needs a file system with hard links, so FAT/exFAT targets fail visibly). Where this proposal and R1 differ, R1 wins: local text is served on demand (NeedText), never cut, never echoed back; remote text reaches the OS clipboard only within 3 s of input in a focused pane; PROD gets text only on paste, multi-line needs a second press; Off registers no channel. Owner request 2026-11-29: copy/paste
doesn't work in the RDP tab; do text and files.

## 1. Goal

- Text both ways: copy on the Mac/PC, paste in the remote session, and back.
- Files both ways: copy files on the remote (Explorer) and get them locally; give local files to the remote so
  Ctrl+V in Explorer pastes them.
- Same security bar as the rest of the RDP tab (RDP_EMBED_R1, RDP_TAB_IMPL_R1/R2): the helper stays the only code that
  parses server bytes; the app never trusts remote data; nothing reaches the local clipboard or disk without the user
  being in that tab.

## 2. Building blocks

- `ironrdp-cliprdr = "=0.9.0"` (MS-RDPECLIP static channel `CLIPRDR`; matches our pinned ironrdp-pdu 0.11 /
  ironrdp-svc 0.10 / ironrdp-core 0.3; published 2026-10-27). Client role, delayed rendering, FileGroupDescriptorW,
  FileContents (size + range), clipboard locks, transfer timeouts, loop detector.
- GPUI clipboard: text everywhere; file paths (`ClipboardEntry::ExternalPaths`) on macOS and Windows clipboards; on
  Linux file paths only through drag-and-drop.

## 3. Where things run

- **Helper (`MyTerm-rdp-engine`)**: adds the `CLIPRDR` static channel with a backend that only bridges to the pipe.
  It never touches the OS clipboard or the file system for clipboard data (keeps the helper sandboxable).
- **App (`rdp_view.rs`)**: owns the OS clipboard, the user prompts, and all file reads/writes.
- **Pipe protocol (`crates/rdp/src/proto.rs`)**: new commands/events below, each bounded by `MAX_MESSAGE` (4 MiB).

New pipe messages (proposal):

| Direction | Message | Meaning |
|---|---|---|
| app → helper | `ClipboardText(String)` | local text clipboard to advertise (CF_UNICODETEXT) |
| app → helper | `ClipboardFiles(Vec<FileMeta>)` | local files to advertise (FileGroupDescriptorW): name, size, mtime, dir flag |
| app → helper | `FileChunk { stream, data }` / `FileChunkError { stream }` | answer to a remote FileContents request |
| app → helper | `FetchRemoteFiles` / `FetchChunk { stream, index, offset, len }` / `CancelFetch` | user asked to save remote files |
| helper → app | `RemoteText(String)` | remote copied text (fetched eagerly, capped) |
| helper → app | `RemoteFiles(Vec<FileMeta>)` | remote copied files (metadata only) |
| helper → app | `NeedChunk { stream, index, offset, len }` | remote wants bytes of a local file |
| helper → app | `RemoteChunk { stream, data }` / `RemoteChunkFailed { stream }` | bytes the app asked for |

## 4. Text

- **Local → remote**: when the tab gets keyboard focus (click/Enter) and on every paste shortcut while focused, the app
  reads the OS text clipboard; if it changed since the last advertise, it sends `ClipboardText`. The helper calls
  `initiate_copy([CF_UNICODETEXT])` and answers `FormatDataRequest`s from that text (delayed rendering on the remote).
  Cap 1 MiB of UTF-16 on the wire; larger text is not offered and the strip says so.
- **Remote → local**: on a server FormatList with CF_UNICODETEXT the helper requests it (`initiate_paste`), caps the
  response at 1 MiB, decodes UTF-16 (lossy, NUL-terminated) and sends `RemoteText`. The app writes it to the OS
  clipboard **only if the tab has had user input in the last N seconds (proposal 10 s) or has focus** — a background
  remote can't overwrite the local clipboard behind the user's back. Otherwise it keeps it and offers "Copy remote
  clipboard" in the strip.
- Polling: none (idle 0 %). Local changes are picked up at focus/paste time only.

## 5. Files

- **Local → remote**: sources are (a) file paths on the OS clipboard (macOS/Windows) when the tab gets focus/paste,
  (b) drag-and-drop onto the tab, (c) "Send files…" in the strip. The app builds `FileMeta` (flat list in v1: regular
  files only, directories later), keeps the paths in memory, sends `ClipboardFiles`. The helper calls
  `initiate_file_copy`. Remote `FileContentsRequest` (SIZE / RANGE) → `NeedChunk` → the app reads exactly that range
  (≤ 1 MiB per request, re-checks the file is still the same size/mtime, no following symlinks out of what was
  offered) → `FileChunk`. The strip shows "3 files ready to paste in the remote window (Ctrl+V)" and progress.
  A request for more than 1 MiB is answered with 1 MiB (a short read, which the server continues from); four
  requests are with the app at once and up to 64 more wait their turn. Every refusal reaches the app as
  `ServeRefused` (not offered any more, out of range, too many at once, read timed out) and the strip names the
  file and the reason; a copy that gets no request for 45 s says it stopped. Leaving the tab while the remote is
  reading withdraws the offer only when that copy ends (RC1, BUG-016).
- **Remote → local**: on a FormatList with FileGroupDescriptorW the helper fetches the file list (metadata only) and
  sends `RemoteFiles`. Nothing is downloaded automatically. The strip shows "Remote clipboard: 3 files, 12 MB ·
  Save…". Save → folder picker (default Downloads) → the app requests chunks sequentially (1 MiB), writes to
  `<name>.part` in the target folder, renames on completion, never overwrites (`name (1).ext`), cancellable.
- Name sanitising (remote names are untrusted): basename only (strip `\` and `/` components), reject `.`/`..`,
  control chars, NUL, Windows device names (`is_windows_device_name`), trailing dots/spaces; length ≤ 255 bytes; a
  dropped entry is reported, not silently renamed. Sizes from the remote are advisory: count bytes received, stop at
  the advertised size + 0, refuse lists over 10 000 entries or totals over free disk space; confirm above 4 GiB.
  Written files get mode 0644/0600 (no exec bit); no quarantine bypass on macOS (files get the normal quarantine xattr
  as downloaded content).

## 6. Policy and production safety

- Per session: **Clipboard: Text and files / Text only / Off** (new "In a tab" option). Default: Text and files; for
  sessions marked **PROD: Text only**, files off by default (a misplaced paste of files onto production is costly).
- Global kill switch in Settings > Remote desktop ("Allow clipboard in RDP tabs").
- The identity strip shows a clipboard indicator when the channel is active; file transfers show the host name.
- Nothing about clipboard content is logged (lengths and counts only).

## 7. Alternatives considered

- **Helper reads/writes the OS clipboard and files itself**: simpler pipe, but puts OS integration and file system
  writes into the process that parses server bytes, and breaks the later sandbox. Rejected.
- **Drive redirection (RDPDR) instead of clipboard file transfer**: robust for big transfers and folders, but a much
  larger attack surface (remote gets a live view of a local folder). Better as a later, opt-in feature.
- **Eager download of remote files**: rejected (remote could fill the disk; user didn't ask).

## 8. Questions for review

1. Is "write remote text to the OS clipboard only after recent input in that tab" the right guard, or should remote →
   local text always need an explicit action?
2. File transfer default for non-PROD sessions on, PROD text-only: right defaults?
3. Chunk size 1 MiB over the 4 MiB pipe, sequential: any reason to pipeline (throughput vs memory)?
4. Anything in the remote→local file path (sanitising, `.part` + rename, no overwrite) that is still exploitable?
5. Directories in v1 or later?
