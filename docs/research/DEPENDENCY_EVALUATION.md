# Dependency & License Evaluation (T1.4)

Status: research output for milestone M01, card T1.4. Collected 2026-11-27.
Input to the M02 bake-off and to the stack ADRs. Platform limitations are in `PLATFORM_GAPS.md`; the license policy is enforced by `/deny.toml`.

## How to read this

Every factual claim carries one label:

- **verified (source)**: checked on 2026-11-27 against a primary source. Source codes:
  - `crates.io`: crates.io API (`/api/v1/crates/<name>`), read 2026-11-27.
  - `gh:<repo>`: GitHub API (repo metadata, releases, tags, commit counts) or a file read from that repo's default branch on 2026-11-27.
  - `src:<repo>/<path>`: the source file itself, read on 2026-11-27.
  - `RustSec`: local clone of `rustsec/advisory-db` at commit `c9f6c91a4` (2026-11-26).
  - `npm`: registry.npmjs.org.
  - `web:<url>`: a fetched primary web page.
- **unverified**: from memory or secondary sources. Must be confirmed before a decision rests on it.

"Activity" = non-yanked releases in the 12 months to 2026-11-27 (crates.io) and/or commits on the default branch in the same window (GitHub API).

**Limits of this pass.** The session's web-search budget ran out early. After that, verification used only the GitHub API, crates.io, npm, RustSec, and a few fetches of primary documentation pages. Claims that need other sources (Apple notarization rules, X410 terms, Chromium internals, Windows in-box OpenSSH versions, Typometer) stay **unverified** and are listed in §5.

## 1. Summary table

License column: SPDX as declared by the package (crates.io/npm) unless noted. Red flags are marked ⚠.

| Area | Candidate | Latest (date) | License | Activity (12 mo) | Pre-1.0 | C/other toolchain | Verdict for M02 |
|---|---|---|---|---|---|---|---|
| UI | **GPUI** (`gpui`) | crates.io 0.2.2 (2025-10-22); real development in the Zed monorepo | Apache-2.0 | 0 crates.io releases; Zed repo 7,960 commits | yes | no C; Metal/DX11/wgpu | Bake-off candidate #1. Must pin a git rev. |
| UI | gpui-kit / gpui-component | 0.11.0 (2026-11-23) | Apache-2.0 | active | yes | — | Useful widgets. Depends on `gpui-pre`, a third-party snapshot (see §2.1). |
| UI | Slint | 1.19.1 (2026-11-24) | ⚠ `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0` | 10 releases | no | optional Skia/Qt | **Reject** (license, §2.2) |
| UI | iced | 0.14.0 (2025-12-07) | MIT | 1 release; 928 commits | yes | no | Fallback only. No upstream AccessKit. |
| UI | egui / eframe | 0.37.0 (2026-10-15) | MIT OR Apache-2.0 | 10 releases | yes | no | Prototype/ceiling tool. AccessKit built in. |
| UI | Qt 6 via cxx-qt | cxx-qt 0.10.0 (2026-08-24) | cxx-qt MIT OR Apache-2.0; ⚠ **Qt: LGPL-3.0 / GPL / commercial** | — | — | C++, CMake, Qt SDK | Only by ADR. Banned in `deny.toml`. |
| UI | Tauri 2 | 2.12.7 (2026-11-18) | Apache-2.0 OR MIT | 28 releases | no | WebView2 / WKWebView / WebKitGTK | Fallback option A |
| UI | wry | 0.58.2 (2026-11-26) | Apache-2.0 OR MIT | 17 releases | yes | WebKitGTK 4.1 (GTK3) on Linux | Child webviews X11-only |
| Window | winit | 0.30.13 stable (2026-03-02); 0.31.0-beta.4 | Apache-2.0 | 3 releases | yes | no | Only for P3 ceiling / egui |
| GPU | wgpu | 30.0.2 (2026-11-12) | MIT OR Apache-2.0 | 9 releases | major-version churn | no | Used inside upstream GPUI on Linux/Windows |
| A11y | AccessKit | 0.25.2 (2026-10-25); accesskit_winit 0.34.2 (Apache-2.0 only) | MIT OR Apache-2.0 | 7 releases | yes | no | Already used by upstream GPUI |
| VT | **alacritty_terminal** | 0.26.0 (2026-04-06) | Apache-2.0 | 2 releases | yes | no | Engine candidate A |
| VT | vte (parser only) | 0.15.0 (2025-02-02) | Apache-2.0 OR MIT | 0 releases | yes | no | Basis for "own grid" option |
| VT | **libghostty-vt** (C library) | vt-1.0.2 (2026-11-24); 1.0.0 on 2026-11-06 | MIT | Ghostty repo 5,747 commits | **1.0 C ABI** | ⚠ **Zig 0.17.x** + C | Engine candidate B |
| VT | libghostty-vt (Rust crate, `Uzaaft/libghostty-rs`) | 0.2.2 (2026-09-28) | MIT OR Apache-2.0 | 5 releases | yes | Zig; build.rs downloads Ghostty source | Bindings lag the 1.0 C API (§2.6) |
| VT | wezterm-term | not on crates.io | MIT (repo) | wezterm: last release 2024-02-03 | — | — | Not recommended |
| VT | xterm.js (`@xterm/xterm`) | 6.0.0 (2025-12-22); addon-webgl 0.19.0 | MIT | 1,322 commits | — | JS | Only with option A |
| PTY | portable-pty | 0.9.0 (2025-02-11) | MIT | 0 releases | yes | no | Reference only. Own thin PTY layer (§2.8). |
| PTY | ConPTY NuGet `Microsoft.Windows.Console.ConPTY` | 1.25.261109001 (2026-11-11) | MIT | regular | — | prebuilt DLL/EXE | Bundle conpty.dll + OpenConsole.exe |
| PTY | rustix | 1.1.6 (2026-10-27) | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | active | — | no | Unix PTY syscalls |
| PTY | nix | 0.32.0 (2026-11-14) | MIT | active | yes | no | Alternative to rustix |
| SSH | **russh** | 0.65.4 (2026-11-21) | Apache-2.0 | **33 releases**; ≥100 commits | yes, heavy churn | aws-lc-rs (C) or ring | Primary transport |
| SSH | russh-sftp | 4.0.0 (2026-11-21) | Apache-2.0 | 7 releases | — | no | SFTP candidate |
| SSH | ssh2 / libssh2-sys | 0.9.7 / 0.3.4 (2026-11-05) | MIT OR Apache-2.0 (libssh2 itself BSD-3-Clause) | 2 releases | yes | C (libssh2 + OpenSSL) | Not recommended |
| SSH | libssh via libssh-rs | 0.3.8 (2026-07-05) | ⚠ crate says MIT, **links LGPL-2.1 libssh** | — | yes | C, OpenSSL | **Banned** in `deny.toml` |
| SSH | OpenSSH (system binary) | OpenSSH 10.6 upstream; Win32-OpenSSH 10.4.0.0p1-Preview (2026-10-20) | BSD-style (unverified exact) | — | — | external process | Fallback transport |
| Crypto | aws-lc-rs / aws-lc-sys | 1.19.0 / 0.47.0 (2026-10-28) | ISC AND (Apache-2.0 OR ISC); sys adds MIT, BSD-3-Clause, MIT-0 | 15 releases | — | C compiler; NASM on Win x64 (prebuilt objects available); clang-cl on Win ARM64 | Default russh backend |
| Crypto | ring | 0.17.14 (2025-03-11) | Apache-2.0 AND ISC | 0 releases | yes | C/asm | Backup backend |
| SFTP | openssh-sftp-client | 0.15.12 (2026-11-04) | MIT | active | yes | needs `ssh` binary | Pattern for the OpenSSH fallback |
| RDP | **IronRDP** | ironrdp 0.17.0 (2026-07-10) | MIT OR Apache-2.0 | 4 releases; 1,006 commits | yes | no (H.264 optional C) | Primary RDP |
| RDP | FreeRDP | 3.33.1 (2026-11-10) | Apache-2.0 | 5,537 commits | — | ⚠ C, CMake, OpenSSL, many optional deps | Reference only |
| VNC | vnc-rs | 0.6.1 (2026-11-12) | MIT OR Apache-2.0 | active | yes | no | Only maintained Rust RFB client found |
| VNC | rfb (Oxide) | 0.1.0 (2022-05-02) | MPL-2.0 | — | yes | no | Server-side only. Not useful. |
| VNC | vnc (whitequark) | 0.4.0 (2016-08-29) | MIT/Apache-2.0 | repo last push 2021 | yes | no | Unmaintained |
| DB | **rusqlite** (bundled) | 0.43.0 (2026-11-15); libsqlite3-sys 0.40.0 | MIT (SQLite: public domain) | 9 releases | yes | C compiler | Use, `bundled` feature |
| DB | sqlx | 0.9.1 (2026-11-18) | MIT OR Apache-2.0 | active | yes | — | Not needed (async/multi-DB overhead) |
| Fuzzy | nucleo / nucleo-matcher | 0.5.0 (2024-04-02) / 0.3.1 (2024-02-20) | MPL-2.0 | 0 releases; 3 commits | yes | no | Use, with a maintenance watch |
| Fuzzy | fuzzy-matcher | 0.3.7 (2020-10-04) | MIT | repo **archived** | yes | no | Reject |
| Fuzzy | frizbee | 0.13.0 (2026-08-13) | MIT | active | yes | no (SIMD) | Bench alternative |
| Keychain | **keyring** v4 + keyring-core + store crates | keyring 4.2.0 (2026-08-29); keyring-core 1.1.0 (2026-11-20) | MIT OR Apache-2.0 | 16 releases | core is 1.x | D-Bus (dbus variant needs libdbus) | Use keyring-core + per-OS stores |
| Serial | serialport | 4.10.1 (2026-09-08) | MPL-2.0 | 2 releases | no | ⚠ libudev on Linux by default | Use (MPL-2.0 is allowed) |
| Async | tokio | 1.54.1 (2026-10-21) | MIT | 23 releases | no | no | Use |
| Compress | lz4_flex | 0.14.2 (2026-11-15) | MIT | 11 releases | yes | no | Use for the cold scrollback tier |
| Compress | zstd | 0.14.5 (2026-11-24) | BSD-3-Clause | 9 releases | yes | C (zstd-sys) | Optional |
| Alloc | mimalloc | 0.1.52 (2026-05-22) | MIT | 4 releases | yes | C (cc build) | Use if measured better |
| Updates | minisign-verify | 0.3.0 (2026-09-25) | MIT | 2 releases | yes | no | Use in the app (verify only) |
| Updates | minisign / rsign2 | 0.10.0 / 0.6.7 (2026-09-25) | MIT | — | yes | no | Release tooling only |
| Fonts | JetBrains Mono / Cascadia Code / IBM Plex Mono / Iosevka | v2.304 (2023-01-14) / v2407.24 (2024-11-27) / repo active / v34.9.2 (2026-11-26) | OFL-1.1 (Cascadia and Plex have a Reserved Font Name ⚠) | — | — | — | Bundle one, unmodified |
| Icons | Lucide / Phosphor / Codicons | 1.82.0 (2026-11-27) / repo / 0.0.46-24 | ISC (+MIT for Feather-derived icons) / MIT / ⚠ CC-BY-4.0 (font) + MIT (code) | active | — | — | Lucide or Phosphor |
| External | mosh | 1.4.0 (2022-10-27) | ⚠ GPL-3.0 (+ App Store exception) | 20 commits | — | C++, protobuf | External binary only, P2 |
| External | XQuartz / VcXsrv / X410 / WSLg | XQuartz 2.8.6 (2026-07-14); VcXsrv 21.1.16.1 (2025-03-10); WSLg v1.0.66 (2025-02-26) | XQuartz unverified; ⚠ VcXsrv repo GPL-3.0; X410 proprietary (unverified); WSLg MIT | — | — | — | Do not bundle. Detect and link. |

## 2. Per-dependency sections

### 2.1 GPUI (Zed)

- **Version/registry:** crates.io `gpui` 0.2.2, published 2025-10-22, Apache-2.0. No crates.io release since then. Owners are Zed staff plus the `zed-industries` team (verified, crates.io). Since 2026-02-19 the platform code has been split into `gpui_platform`, `gpui_macos`, `gpui_windows`, `gpui_linux`, `gpui_wgpu` and others (verified, src:zed `crates/`, history of `crates/gpui_wgpu`). Those crates are not on crates.io, so the crates.io `gpui` predates the current architecture. **Consequence: pin a git revision of `zed-industries/zed`.** That needs an `allow-git` entry in `deny.toml`, added by the ADR.
- **Third-party snapshot:** `gpui-pre` / `gpui-pre-platform` 0.3.14 (2026-11-23, Apache-2.0) describe themselves as snapshots of `zed@f126950`. They are owned by a single crates.io user (`huacnlee`, the gpui-kit maintainer), not by Zed (verified, crates.io owners). gpui-kit 0.11.0 pins `gpui-pre =0.3.14` (verified, src:longbridge/gpui-kit `Cargo.toml`). Convenient, but it is a one-person republication. Treat it as a supply-chain risk and prefer a direct git pin.
- **License:** `gpui`, `gpui_platform`, `gpui_linux`, `gpui_windows`, `gpui_macos`, `gpui_wgpu`, `gpui_util` and `gpui_macros` are Apache-2.0. Zed's `terminal` and `terminal_view` crates are **GPL-3.0-or-later** (verified, src:zed `crates/*/Cargo.toml`). Rule: never copy code from Zed's app crates.
- **Platforms:** macOS (Metal); Windows (DirectX 11 + DirectWrite per PERF-001 [V], not re-checked); Linux through `gpui_wgpu`. On Linux that crate enables `wgpu::Backends::VULKAN | wgpu::Backends::GL` and detects CPU (software) adapters, flagging them as `is_software_emulated` (verified, src:zed `crates/gpui_wgpu/src/wgpu_context.rs`, `wgpu_renderer.rs`). Whether llvmpipe actually meets the NOGPU budget is **unverified** (bake-off P1). Linux supports Wayland (with wlr and plasma protocols) and X11 via features (verified, src:zed `crates/gpui_linux/Cargo.toml`).
- **Accessibility:** upstream GPUI merged AccessKit integration on 2026-05-27 ("gpui: Accesskit support (#56065)"), with later commits up to 2026-09-23. `gpui_macos` depends on `accesskit_macos`, `gpui_windows` on `accesskit_windows`, and `gpui_linux` on `accesskit_unix`. There is a guide module `_accessibility.rs` and an `examples/a11y.rs` (verified, src:zed). Whether Zed's own UI sets accessibility roles, and whether this works with VoiceOver, NVDA and Orca, is **unverified** (P4e).
- **IME:** the `InputHandler` trait has `marked_text_range` and `replace_and_mark_text_in_range` (verified, src:zed `crates/gpui/src/platform.rs`). That is the API surface for pre-edit text. Behaviour per input stack is **unverified** (P4c).
- **Custom GPU surfaces:** the `Surface` element accepts only a CoreVideo `CVPixelBuffer` and exists only on macOS/iOS (verified, src:zed `crates/gpui/src/elements/surface.rs`). On Windows/Linux, RDP/VNC frames have to go through `img`/`canvas` or a fork. Bake-off P4d.
- **Security history:** no RustSec advisories for `gpui` (verified, RustSec).
- **Replacement strategy:** keep the UI-agnostic core (≤ 30 % toolkit-dependent code, PERF-001 §2.7). Fallbacks: Tauri (A) or Qt (D, needs ADR).

### 2.2 Slint

- 1.19.1 (2026-11-24). License expression `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0` (verified, crates.io).
- ⚠ **Royalty-free license terms** (verified, src:slint-ui/slint `LICENSES/LicenseRef-Slint-Royalty-free-2.0.md`):
  - it applies only to desktop, mobile and web applications;
  - it requires an `AboutSlint` widget or a public attribution badge;
  - it does not permit embedded systems;
  - it does not permit distributing an application that exposes Slint's APIs.
- These terms are not OSI-approved. They would restrict anyone redistributing or forking MyTerm, and the "exposes the APIs" clause conflicts with a plugin system. The GPL-3.0 option is incompatible with Apache-2.0 distribution.
- **Verdict: reject.** `deny.toml` rejects it automatically, because the `LicenseRef-*` terms and GPL-3.0 are not in the allow-list.

### 2.3 iced, egui, winit, wgpu, AccessKit

- **iced** 0.14.0 (2025-12-07), MIT. Upstream `Cargo.toml` pins a **forked winit** (`iced-rs/winit` git rev) and a forked cosmic-text, and has **no AccessKit dependency** (verified, src:iced-rs/iced `Cargo.toml`). COSMIC's terminal (`pop-os/cosmic-term`) uses `alacritty_terminal` 0.26 and is **GPL-3.0-only**: do not copy from it (verified, src:pop-os/cosmic-term `Cargo.toml`).
- **egui** 0.37.0 (2026-10-15), MIT OR Apache-2.0, MSRV 1.95. It depends on `accesskit` directly (verified, src:emilk/egui `crates/egui/Cargo.toml`).
- **winit** 0.30.13 is the stable line (2026-03-02); 0.31 has been in beta since 2025-11 (0.31.0-beta.4, 2026-10-24). Apache-2.0 (verified, crates.io). API churn is expected at 0.31.
- **wgpu** 30.0.2 (2026-11-12), MIT OR Apache-2.0. A new major version roughly every quarter (verified, crates.io version list).
- **AccessKit** 0.25.2 (2026-10-25), MIT OR Apache-2.0; `accesskit_winit` 0.34.2 is Apache-2.0 only (verified, crates.io). It is used by upstream GPUI, egui, and Slint's winit backend (verified, sources above).
- RustSec: no advisories for any of these (verified).

### 2.4 Qt (option D)

- Qt's primary open-source license is LGPLv3. Some parts are GPL-only. LGPL use requires (verified, web:qt.io/development/open-source-lgpl-obligations):
  - delivering the complete source of Qt or a written offer for it;
  - dynamic linking, or the application falls under the LGPL;
  - letting users relink and run a modified Qt, with enough installation information to do so;
  - giving users the license text and a prominent notice.
- The page does not name the GPL-only modules. Which ones they are is **unverified**.
- ⚠ Consequences for MyTerm:
  - dynamic Qt frameworks in every installer;
  - a Qt source offer;
  - the relinking requirement conflicts with locked-down distribution channels;
  - a C++/CMake toolchain on 6 targets.
- `cxx-qt`, `cxx-qt-lib` and `qmetaobject` are banned in `deny.toml` until an ADR accepts option D.

### 2.5 Tauri 2 + wry + xterm.js (option A)

- tauri 2.12.7 (2026-11-18), Apache-2.0 OR MIT; 3.0.0-alpha.6 exists, so a major upgrade is coming (verified, crates.io). RustSec: two 2022 advisories, both Tauri 1.x filesystem-scope bypasses, fixed in 1.0.6/1.1.2 (verified, RustSec).
- wry 0.58.2 (2026-11-26). `build_as_child` works on macOS, Windows and **Linux X11 only**; the README recommends `build_gtk` for Wayland. The Linux engine is `webkit2gtk` crate v3 (WebKitGTK 4.1, GTK3) with `gtk` 0.19 (verified, src:tauri-apps/wry `README.md`, `Cargo.toml`). The RustSec "gtk-rs GTK3 unmaintained" advisories were **withdrawn on 2026-08-14** (verified, RustSec).
- WebKitGTK problems (verified, web:v2.tauri.app/develop/debug/linux-graphics):
  - blank windows, flicker and resize crashes, mostly on NVIDIA;
  - workarounds: `__NV_DISABLE_EXPLICIT_SYNC=1`, `WEBKIT_DISABLE_DMABUF_RENDERER=1`, `WEBKIT_DISABLE_COMPOSITING_MODE=1`;
  - WebGL2 may silently fall back to a software rasterizer, and WebKitGTK masks the renderer string;
  - the page recommends a non-WebGL fallback on Linux.
- xterm.js `@xterm/xterm` 6.0.0 and `@xterm/addon-webgl` 0.19.0, both published 2025-12-22, MIT (verified, npm).
  - The flow-control guide states throughput of 5–35 MB/s and a hard-coded write-buffer limit of about 50 MB; data beyond it is discarded. It recommends watermark flow control with HIGH ≤ 500 KB for responsive Ctrl-C (verified, src:xtermjs/xtermjs.org `_docs/guides/flowcontrol.md`).
  - Buffer cells take 3 × `Uint32` = 12 bytes (verified, src:xtermjs/xterm.js `src/common/buffer/BufferLine.ts`, `CELL_INDICIES = 3`).

### 2.6 Terminal engines

**alacritty_terminal** 0.26.0 (2026-04-06), Apache-2.0, MSRV 1.85 (verified, crates.io). Two releases in 12 months, so releases are slow; the Alacritty repo was pushed 2026-11-18.

- The `Cell` struct has `c: char`, `fg`, `bg`, `flags` and `extra: Option<Arc<CellExtra>>`. A unit test asserts `size_of::<Cell>() <= 24` on 64-bit (verified, src:alacritty `alacritty_terminal/src/term/cell.rs`).
- `grid/storage.rs` has no eviction callback: rows are recycled in a ring buffer with a 1,000-row cache (verified by reading the public functions of `Storage`; a hidden hook elsewhere is unlikely but not ruled out).
- PTY I/O:
  - Unix uses `polling` with `O_NONBLOCK` and `rustix-openpty` (verified, src:`alacritty_terminal/src/tty/unix.rs`).
  - Windows loads `conpty.dll` from PATH or next to the executable if present and falls back to kernel32, so the Windows Terminal `OpenConsole.exe` is used when shipped (verified, src:`alacritty_terminal/src/tty/windows/conpty.rs`).
- RustSec: none (verified).

**vte** 0.15.0 (2025-02-02), Apache-2.0 OR MIT. No release in 12 months; the repo was pushed 2026-11-26 (verified, crates.io, gh). RustSec: none.

**libghostty-vt** (C library):

- **1.0.0 tagged 2026-11-06** as a signed tag `vt-1.0.0`; latest is `vt-1.0.2` (2026-11-24). License MIT (verified, gh:ghostty-org/ghostty tags, `LICENSE`).
- Versioning and ABI (verified, src:ghostty `PACKAGING-LIBGHOSTTY.md`):
  - versioned independently of the app;
  - symbol versioning on Linux (`GHOSTTY_VT_1.0`);
  - CI ABI checks that allow additions only.
- Distribution (verified, same file):
  - signed (minisign) source tarballs and prebuilt files on `release.files.ghostty.org`;
  - prebuilt files include an XCFramework, WASM, and **Windows zips for x86_64 and aarch64 built with the `windows-gnu` ABI**;
  - the Windows tree includes `ghostty-vt-static.lib`.
- Build (verified, same file):
  - requires the **exact Zig minor version** (1.0.0 needs Zig 0.17.x);
  - SIMD paths use simdutf and Highway, both bundled and linked;
  - linked third-party code is Apache-2.0 OR MIT (simdutf), Apache-2.0 OR BSD-3-Clause (Highway) and MIT (translate_c), per `deps/libghostty-vt-third-party.json`.
- Linking a windows-gnu-built static library into an MSVC Rust binary is **unverified**; it is the six-target build question for P0.

**libghostty-vt** (Rust crate, `Uzaaft/libghostty-rs`): 0.2.2 (2026-09-28), MIT OR Apache-2.0, MSRV 1.90 on crates.io (the README says 1.96). It is a community binding with one main maintainer, 422 stars and 459 commits in 12 months (verified, crates.io, gh).

- docs.rs states all types are `!Send` and `!Sync` and the API is unstable (verified, web:docs.rs/libghostty-vt).
- `build.rs` **downloads the Ghostty source at build time** from a pinned commit unless `GHOSTTY_SOURCE_DIR` is set. The README still calls libghostty-vt "pre-1.0", and the checked-in bindings follow the pinned commit (verified, src:Uzaaft/libghostty-rs `README.md`).
- ⚠ Implications:
  - set `GHOSTTY_SOURCE_DIR` to a vendored, minisign-verified tarball, so the build is hermetic;
  - `!Send` means each terminal's state lives on one thread, which conflicts with PERF-001's shared `term-rt` worker pool unless terminals are pinned to threads (a design input for P0);
  - expect to maintain our own bindings against the 1.0 C ABI.
- Another crate, `ghostty-vt` 0.9.0+ghostty-vt.1.0.1 (Apache-2.0, repo `prabirshrestha/gpui-cn`), also exists (verified, crates.io). Not evaluated.

**wezterm-term**: not published on crates.io (verified, crates.io 404). MIT in the repo. WezTerm's last tagged release is 2024-02-03, with 202 commits in 12 months (verified, gh). Not recommended.

### 2.7 xterm.js (option A only)

See §2.5. MIT. No RustSec relevance. Throughput ceiling and the 50 MB discard limit are verified. The WebGL context cap per page is **unverified**.

### 2.8 PTY

- **portable-pty** 0.9.0 (2025-02-11), MIT. No release in 21 months, but the in-repo `pty/` directory still gets commits (2026-08 to 2026-09, for example winapi → windows-sys). `MasterPty::try_clone_reader` returns `Box<dyn std::io::Read + Send>`, a blocking reader. On Unix, `as_raw_fd()` is exposed, so the fd can be registered with a reactor (verified, src:wezterm `pty/src/lib.rs`, crates.io).
- **ConPTY redistributable:** NuGet `Microsoft.Windows.Console.ConPTY` (verified, src:microsoft/terminal `src/winconpty/package/winconpty.nuspec`, releases):
  - license expression **MIT**;
  - ships `conpty.dll` + `OpenConsole.exe` for x86, x64 and **ARM64**;
  - "should work on all versions of Windows 10.0.17763.0 and above";
  - published with every Windows Terminal release, latest stable 1.25.261109001 (2026-11-11).
  - The in-box API: `CreatePseudoConsole` requires Windows 10 1809 / Server 2019, and its I/O handles are "currently restricted to synchronous I/O" (verified, web:learn.microsoft.com/windows/console/createpseudoconsole).
- **rustix** 1.1.6, **nix** 0.32.0: active. RustSec:
  - rustix RUSTSEC-2026-0486 (unsound xattr, fixed in 1.1.6);
  - nix RUSTSEC-2021-0119 (old, fixed).
- **Recommendation:** a small in-house PTY crate on rustix (Unix, reactor-driven) plus bundled ConPTY (Windows, one blocking thread per PTY). Use `alacritty_terminal::tty` as reference code (Apache-2.0).

### 2.9 SSH

**russh** 0.65.4 (2026-11-21), Apache-2.0, MSRV 1.89 (verified, crates.io).

- The GitHub repo moved from `warp-tech/russh` to **`Eugeny/russh`** (verified, gh redirect). One lead maintainer.
- 33 releases in 12 months, with minor-version bumps (breaking) almost monthly: expect upgrade work.
- Features (verified, src:Eugeny/russh v0.65.4 `russh/Cargo.toml`): `aws-lc-rs` (default), `ring`, `rsa` (default), `flate2` (default), `des` and `dsa` (both insecure, opt-in).
- Capabilities verified in source (src:Eugeny/russh v0.65.4):
  - client auth methods: `none`, password, keyboard-interactive, publickey (including external `Signer`/agent), OpenSSH certificates (`authenticate_openssh_cert`, `authenticate_certificate_with`);
  - **`authenticate_gssapi_with_mic`**, added 2026-08-11 in "feat(client): support gssapi-with-mic auth (#738)". The caller must supply a `GssapiAuthenticator` (no Kerberos library is bundled), so we would add `libgssapi`/`cross-krb5` (MIT, needs system GSSAPI) on Unix and `sspi` (MIT OR Apache-2.0, Devolutions) on Windows;
  - **X11:** `Channel::request_x11` and a client handler for server-opened `x11` channels (`russh/src/channels/mod.rs`, `client/session.rs`);
  - **`sk-ecdsa-sha2-nistp256` / `sk-ed25519`** appear in the accepted algorithms, and the agent client handles `sk-` signatures. FIDO keys should therefore work **through an ssh-agent**. russh has no direct FIDO/HID access;
  - flow control: per-channel `window_size` / `target_window_size` and `adjust_window_size` exist, and server-side channel queues are bounded by `channel_buffer_size`. **Whether the client re-opens the window only after the application consumes data is unverified.** It is the P5 `yes`-flood test.
- RustSec advisories (all fixed in 0.65.x; verified, RustSec):
  - RUSTSEC-2024-0450 (packet-length memory exhaustion, <0.44.1);
  - 2026-0154 (32-bit allocation, <0.60.3);
  - 2026-0496 (pre-auth keyboard-interactive allocation, <0.60.1);
  - 2026-0494 (fields allocated before size check, <0.61.0);
  - 2026-0493 (unbounded decompression, <0.61.1);
  - 2026-0492 (client handler callbacks for channels the client never opened, <0.63.1);
  - 2026-0495 (agent signs confirm-constrained keys without confirm, <0.65.0).
  - Seven advisories in 2026 show both active fuzzing and a large attack surface. **Track RustSec weekly and keep `cargo deny check advisories` as a hard CI gate.**
- `rsa` 0.10 is used; RUSTSEC-2023-0071 (Marvin) is listed as patched in ≥ 0.10.0 (verified, RustSec).

**russh-sftp** 4.0.0 (2026-11-21), Apache-2.0, 7 releases (verified, crates.io). Separate maintainer (`AspectUnk`). Pipelining depth and `limits@openssh.com` support are **unverified**; we may need our own SFTP client (PERF-001 §4.5).

**ssh2 / libssh2:** ssh2 0.9.7 (2026-11-05). libssh2 is BSD-3-Clause; its last release is 1.11.1 (2024-10-16), with 944 commits since (verified, gh). C build with OpenSSL. PERF-001's "feature gaps, slow SFTP" remains **unverified**. Not recommended.

**libssh:** ⚠ LGPL-2.1. The `libssh-rs-sys` crate **declares `license = "MIT"`**, but its `vendored` feature "causes a static version of libssh to be compiled and linked" (verified, src:wez/libssh-rs `README.md`, `libssh-rs-sys/Cargo.toml`, `.gitmodules`). Static LGPL linking would oblige us to provide relinkable object files. **cargo-deny's license check cannot see this, so the crate is banned by name.**

**OpenSSH (external process):**

- Upstream portable is at OpenSSH 10.6 (verified, src:openssh/openssh-portable `version.h`).
- Win32-OpenSSH's latest release is **10.4.0.0p1-Preview** (2026-10-20). Every recent Win32-OpenSSH release is tagged Preview or Beta (verified, gh releases).
- ControlMaster: issue #1328 "Support for Control Master" has been open since 2019-01-23, and #405 (ControlPath fails) since 2016 (verified, gh issues). Do not design around multiplexing on Windows.
- The in-box Windows OpenSSH version per Windows build is **unverified**.

**aws-lc-rs** 1.19.0 / aws-lc-sys 0.47.0 (2026-10-28) (verified, crates.io, src:aws/aws-lc-rs `book/src/requirements/*.md`):

- Build needs only a C compiler on Linux and macOS. On `x86_64-pc-windows-msvc`, NASM is recommended; prebuilt NASM objects avoid it. On `aarch64-pc-windows-msvc`, clang-cl is required.
- CMake and Go are needed only for FIPS builds.
- RustSec: five aws-lc-sys advisories in 2026 (X.509 name constraints, AES-CCM timing, PKCS7 ×2, CRL scope), all fixed in ≥ 0.39.0.

**ring** 0.17.14 (2025-03-11), no release in 20 months. RustSec RUSTSEC-2025-0007 "unmaintained" was **withdrawn** 2025-02-22, with the note that things are back to normal. RUSTSEC-2025-0009 (AES panic with overflow checks) is fixed in 0.17.12 (verified, RustSec). Keep it as the alternative backend only.

### 2.10 RDP / VNC

**IronRDP:** crates `ironrdp` 0.17.0 (2026-07-10), MIT OR Apache-2.0, MSRV 1.89. 1,006 commits in 12 months; Devolutions-backed (verified, crates.io, gh).

- README codecs (verified, src:Devolutions/IronRDP `README.md`): client decoding of raw, Interleaved RLE, RDP 6.0 and RemoteFX; ClearCodec, RemoteFX Progressive, ZGFX and EGFX as libraries. Production users include Cloudflare Access.
- **H.264:** `ironrdp-egfx` supports "H.264/AVC420 and AVC444". OpenH264 integration is optional and off by default (verified, src:`crates/ironrdp-egfx/README.md`):
  - `openh264-bundled` compiles OpenH264 from source and has **no Cisco patent coverage**;
  - `openh264-libloading` loads Cisco's prebuilt binary, which has patent coverage under Cisco's terms;
  - `ironrdp-client/src/h264.rs` also mentions a Media Foundation decoder.
  - ⚠ Patent/legal flag (not copyleft): prefer OS decoders (Media Foundation, VideoToolbox, VA-API) or Cisco's runtime-downloaded binary.
- `openh264` crate 0.9.10 is BSD-2-Clause (verified, crates.io).

**FreeRDP** 3.33.1 (2026-11-10), Apache-2.0 (verified, gh). A C/CMake build with OpenSSL. Its optional codec dependencies (for example FFmpeg, which is LGPL/GPL) are **unverified**. Use it as an interop reference only.

**VNC:** `vnc-rs` 0.6.1 (2026-11-12), MIT OR Apache-2.0, client-side, tokio, also WASI (verified, crates.io, src:HsuJv/vnc-rs `README.md`).

- Supports Tight, ZRLE and Raw encodings; TRLE is untested; Hextile and RRE are not implemented.
- ⚠ It rejects framebuffers over 8,294,400 pixels (3840×2160) or over 8192 px on either axis, so 5K/6K Macs and multi-monitor servers fail. A patch is needed.
- Auth: VncAuth. Apple ARD and VeNCrypt support are **unverified**.
- Single maintainer, 50 stars.
- Alternatives: `rfb` (Oxide, MPL-2.0) is server-only; `vnc` (whitequark) is unmaintained since 2016.
- **Likely outcome:** fork or write our own RFB client.

### 2.11 Storage, search, keychain, serial

- **rusqlite** 0.43.0 / libsqlite3-sys 0.40.0 (2026-11-15), MIT. The bundled SQLite on the default branch is **3.54.1**, compiled with `SQLITE_ENABLE_FTS5`, FTS3, JSON1, RTREE, STAT4, `SQLITE_THREADSAFE=1`, `SQLITE_DEFAULT_FOREIGN_KEYS=1`, and `SQLITE_ENABLE_LOAD_EXTENSION=1` (verified, src:rusqlite `libsqlite3-sys/build.rs`, `sqlite3/sqlite3.h`). Keep extension loading off at runtime; rusqlite exposes it only behind its `load_extension` feature (**unverified** detail).
  - RustSec for libsqlite3-sys: RUSTSEC-2026-0459 (C SQLite CVE, fixed ≥ 0.39.0) and 2022-0090.
  - RustSec for rusqlite: 2020-0014 and 2021-0128 (old).
  - `bundled-sqlcipher` exists, but we don't need it: secrets live in the keychain.
- **sqlx** 0.9.1: the repo moved to `transact-rs/sqlx` (verified, gh redirect). Not needed.
- **nucleo** 0.5.0 (2024-04-02) / nucleo-matcher 0.3.1, **MPL-2.0** (verified, crates.io). 3 commits and no release in 12 months, so maintenance risk is medium; Helix uses it. MPL-2.0 is file-level copyleft, which is allowed: we use it unmodified, credit it, and publish modified files if we ever patch it. Alternatives: `frizbee` 0.13.0 (MIT, 2026-08-13). `fuzzy-matcher` is archived (verified, gh `archived: true`).
- **keyring** 4.2.0 (2026-08-29): since v4 a thin wrapper (the `v1` feature keeps the old API). The real API is in **keyring-core** 1.1.0 (2026-11-20). Each platform store is a separate crate (verified, src:open-source-cooperative/keyring-rs `README.md`, crates.io):
  - `apple-native-keyring-store` 1.0.3;
  - `windows-native-keyring-store` 1.1.0;
  - `dbus-secret-service-keyring-store` / `zbus-secret-service-keyring-store` 1.0.1;
  - `linux-keyutils-keyring-store` 1.0.0;
  - all MIT OR Apache-2.0.
  - On headless Linux (no Secret Service daemon on the session bus), the Secret Service stores cannot work. keyutils is per-session/kernel and not persistent across reboots (**unverified**). The engineering rules forbid a plaintext fallback, so headless Linux = prompt every time, or the user runs a Secret Service. See PLATFORM_GAPS §3.
  - Use the `zbus` variant (pure Rust) to avoid libdbus.
- **serialport** 4.10.1 (2026-09-08), **MPL-2.0** (verified, crates.io and the repo `LICENSE.txt`). The default feature `libudev` pulls in the libudev C library on Linux (verified, src:serialport-rs `Cargo.toml`). Consider `default-features = false` and a sysfs-based enumeration fallback for musl/Flatpak builds.

### 2.12 Runtime, compression, allocator, updates

- **tokio** 1.54.1 (2026-10-21), MIT. RustSec RUSTSEC-2026-0384 affects 1.54.0 only (`Interval` race, fixed in 1.54.1); RUSTSEC-2026-0386 (`AsyncFd::new` I/O-safety unsound) is fixed in ≥ 1.53.3 (verified, RustSec). We use `AsyncFd` for PTYs, so stay on ≥ 1.54.1.
- **lz4_flex** 0.14.2, MIT. RUSTSEC-2026-0041 (invalid data leaks uninitialised or reused-buffer bytes) is fixed in ≥ 0.12.1 (verified). Relevant because scrollback holds secrets: fuzz the decompressor path and zero reused buffers.
- **zstd** 0.14.5, BSD-3-Clause, wraps C zstd. RUSTSEC-2026-0391/0392/0393 and zstd-sys 2026-0410 are all fixed in current versions (verified). LZ4 is the default for the cold tier (pure Rust); zstd is optional.
- **mimalloc** 0.1.52 (2026-05-22), MIT; libmimalloc-sys vendors both mimalloc v2 and v3 sources (verified, src:purpleprotocol/mimalloc_rust). RUSTSEC-2022-0094 (alignment) is fixed in ≥ 0.1.39. The upstream `microsoft/mimalloc` repo is active (pushed 2026-11-26).
- **minisign-verify** 0.3.0 (2026-09-25), MIT, by jedisct1 (the minisign author). Use it in the app. `minisign` 0.10.0 and `rsign2` 0.6.7 (MIT) are for release tooling. Ghostty itself signs libghostty-vt releases with minisign (verified, PACKAGING-LIBGHOSTTY.md), which is a consistent ecosystem choice.

### 2.13 Fonts and icons

| Asset | License (verified source) | Flag |
|---|---|---|
| JetBrains Mono | OFL-1.1 (gh `OFL.txt`); last release v2.304 (2023-01-14) | Header names no Reserved Font Name. Safest to subset or patch. |
| Cascadia Code | OFL-1.1 **with Reserved Font Name "Cascadia Code"** (gh `LICENSE`) | ⚠ A modified or subsetted build cannot be called "Cascadia Code" |
| IBM Plex Mono | OFL-1.1 **with RFN "Plex"** (gh `LICENSE.txt`) | ⚠ same |
| Iosevka | OFL-1.1 (gh `LICENSE.md`); v34.9.2 (2026-11-26) | — |
| Lucide | ISC, plus MIT for the listed Feather-derived icons (gh `LICENSE`) | Keep both notices |
| Phosphor (core) | MIT (gh `LICENSE`) | — |
| Codicons | `package.json` license **CC-BY-4.0** (icons/font); `LICENSE-CODE` MIT (gh) | ⚠ Attribution required; not OSI "software" license. Avoid or credit. |

OFL fonts may be bundled in an Apache-2.0 application (OFL allows bundling with software). Include the OFL text in THIRD_PARTY_LICENSES. Fonts and icons are outside the cargo graph, so cargo-deny doesn't check them; `cargo xtask licenses` (M04) must.

### 2.14 External programs (never linked)

- **mosh:** GPL-3.0 (verified, gh). Ships a `COPYING.iOS` App Store exception (verified). Last release 1.4.0 (2022-10-27), 20 commits in 12 months. The README covers WSL; no native Windows build is documented there (verified, README read). Plan: detect a user-installed `mosh-client` and run it as a separate process. Never bundle it on Windows; on Linux/macOS, bundling would need a source offer.
- **X servers:**
  - **XQuartz** 2.8.6 (2026-07-14). The repo declares no SPDX license; the exact license is **unverified**.
  - **VcXsrv**: the GitHub mirror `marchaesen/vcxsrv` reports **GPL-3.0**; latest release 21.1.16.1 (2025-03-10) (verified, gh).
  - **X410**: proprietary, sold through the Microsoft Store (**unverified**).
  - **WSLg**: MIT, supported on Windows 11 and up-to-date Windows 10 via the Store WSL. It runs Weston + XWayland inside WSL's system distro and serves Linux GUI apps in WSL (verified, src:microsoft/wslg `README.md`). It is **not** a general X server for native Windows SSH X11 forwarding (inferred from the README; unverified as a hard limit).
  - **Decision input:** do not bundle any X server in v1. Detect them and show setup help.

## 3. Copyleft and license red flags (gate for T1.4)

| # | Component | Obligation | How we comply or avoid |
|---|---|---|---|
| 1 | **Slint** (GPL-3.0 or proprietary royalty-free/commercial) | GPL: whole program GPL. Royalty-free: attribution, no embedded use, no exposing Slint APIs, non-OSI | **Avoid.** Rejected automatically by `deny.toml`. |
| 2 | **Qt** (LGPL-3.0 / GPL / commercial) | Dynamic linking, Qt source offer, user relinking, notices; some modules GPL-only | **Avoid** unless option D wins. Crates banned in `deny.toml`; an ADR must lift the ban. |
| 3 | **libssh** (LGPL-2.1) via `libssh-rs-sys`, which **declares MIT** | Static linking would require relinkable objects | **Banned by name** (cargo-deny can't see it). Use russh plus the OpenSSH process fallback instead. |
| 4 | **Zed app crates** (`terminal`, `terminal_view`, ...: GPL-3.0-or-later) | GPL on copying | Depend only on `gpui*` (Apache-2.0). Never copy code from Zed app crates (review rule). |
| 5 | **cosmic-term** (GPL-3.0-only) | GPL on copying | Don't copy. Use alacritty_terminal itself (Apache-2.0). |
| 6 | **mosh** (GPL-3.0) | Source offer when distributing binaries | External user-installed binary. Not bundled in v1. |
| 7 | **VcXsrv** (GPL-3.0 per repo) | Source offer when distributing | Don't bundle. Link to the upstream download. |
| 8 | **MPL-2.0**: nucleo, serialport (and rfb if ever used) | Publish modified MPL files; keep notices | Allowed. Unmodified use; notices in About and THIRD_PARTY_LICENSES. |
| 9 | **OFL-1.1 with Reserved Font Names**: Cascadia Code, IBM Plex | No modified version under the reserved name | Ship unmodified, or rename if subsetted or patched. Prefer JetBrains Mono for patched builds. |
| 10 | **CC-BY-4.0** (Codicons icons) | Attribution | Prefer Lucide (ISC/MIT) or Phosphor (MIT). |
| 11 | **OpenH264** (BSD-2-Clause code; H.264 patents) | Patent coverage only with Cisco's binary | Not copyleft, but legal: use OS decoders or Cisco's runtime-loaded binary. Never `openh264-bundled` in release builds. |
| 12 | **X410** (proprietary, unverified) | Not redistributable | Not bundled; mention only. |
| 13 | **FreeRDP optional codecs** (FFmpeg etc., unverified) | Possibly LGPL/GPL | Not used. Reference only. |

No other candidate in §1 carries a copyleft license. Everything else is MIT, Apache-2.0, BSD, ISC, Zlib, OFL or public domain.

## 4. Claims from PERF-001 checked

PERF-001 = the performance design review. "Confirmed" = primary source agrees; "Wrong/outdated" = primary source disagrees; "Unverified" = no primary source checked this session.

| # | PERF-001 claim (tag in PERF-001) | Verdict | Source |
|---|---|---|---|
| 1 | `gpui` on crates.io is 0.2.2 from 2025-10-22, Apache-2.0 [V] | **Confirmed**, still the latest. Platform code has since moved to unpublished `gpui_*` crates, so crates.io is even more stale. | crates.io; src:zed `crates/` |
| 2 | Upstream GPUI accessibility: assume "little to none" [V2] | **Wrong/outdated.** AccessKit integration merged 2026-05-27 (#56065), with platform adapters for macOS, Windows and Linux. Real screen-reader quality is still untested. | src:zed `crates/gpui/src/window/a11y.rs` history, `gpui_{macos,windows,linux}/Cargo.toml` |
| 3 | GPUI on Linux required Vulkan; GL/software fallback unverified [M] | **Outdated.** Upstream Linux renders through `gpui_wgpu` with Vulkan or GL backends and recognises CPU adapters. NOGPU performance is still unmeasured. | src:zed `crates/gpui_wgpu/src/wgpu_context.rs` |
| 4 | GPUI has no general custom GPU surface API on all platforms [M] | **Confirmed.** `Surface` takes only a `CVPixelBuffer`, macOS/iOS only. | src:zed `crates/gpui/src/elements/surface.rs` |
| 5 | Zed's application crates are GPL-3.0; `gpui` is Apache-2.0 [M] | **Confirmed** (`terminal`, `terminal_view`: GPL-3.0-or-later). | src:zed `crates/*/Cargo.toml` |
| 6 | `alacritty_terminal` is Apache-2.0 [M] | **Confirmed** (0.26.0, 2026-04-06). | crates.io |
| 7 | `alacritty_terminal` cells are about 24 bytes [M] | **Confirmed** (test asserts ≤ 24 on 64-bit). | src:alacritty `term/cell.rs` |
| 8 | `alacritty_terminal` has no eviction hook for scrollback [M] | **Confirmed** as far as `grid/storage.rs` shows (no callback). | src:alacritty `grid/storage.rs` |
| 9 | `libghostty-vt` is MIT [M] | **Confirmed** (Ghostty LICENSE MIT). The Rust binding crate is MIT OR Apache-2.0. | gh:ghostty-org/ghostty; crates.io |
| 10 | libghostty-vt 1.0 with stable C ABI on 2026-11-06 [V2] | **Confirmed from primary source** (signed tag `vt-1.0.0` dated 2026-11-06; ABI CI and symbol versioning documented). Now at 1.0.2. | gh tags; src:`PACKAGING-LIBGHOSTTY.md` |
| 11 | Rust bindings pre-1.0 (0.2.0) and not thread-safe [V] | **Confirmed, updated:** now 0.2.2. All types `!Send`/`!Sync`. `build.rs` downloads Ghostty source unless told otherwise. | docs.rs; src:Uzaaft/libghostty-rs README |
| 12 | libghostty-vt Windows / Windows-ARM64 build support unverified | **Now verified in part:** official prebuilt x86_64 and aarch64 **windows-gnu** zips exist. MSVC-target linking is unverified. | src:`PACKAGING-LIBGHOSTTY.md` |
| 13 | russh 0.65.x lacks GSSAPI, FIDO/`sk-` keys and X11 (not listed) [V] | **Wrong/outdated** for 0.65.4. GSSAPI-with-mic client auth exists (added 2026-08-11; caller supplies the GSSAPI context). X11 request and channel callbacks exist. `sk-*` algorithms are accepted via agent signatures. Direct FIDO device access is absent. Interop is untested. | src:Eugeny/russh v0.65.4 `auth.rs`, `client/mod.rs`, `channels/mod.rs`, `keys/key.rs` |
| 14 | "I recall an X11 channel request in the russh API" [M] | **Confirmed** (`Channel::request_x11`). | same |
| 15 | russh window replenishment behaviour has varied; verify [M] | **Unverified** (window APIs exist; consumption-tied behaviour needs the P5 test). | src (partial) |
| 16 | ControlMaster is not available in Windows OpenSSH [M] | **Confirmed** (Win32-OpenSSH issue #1328 open since 2019). | gh issues |
| 17 | libssh is LGPL-2.1 [M] | **Confirmed.** New finding: `libssh-rs-sys` declares MIT while vendoring it. | src:wez/libssh-rs README |
| 18 | libssh2 has feature gaps and slow SFTP [M] | **Unverified.** | — |
| 19 | IronRDP is Apache-2.0/MIT, with RLE/RDP6/RemoteFX and production users [V]; H.264 unverified | **Confirmed.** H.264 AVC420/AVC444 now **verified** in `ironrdp-egfx` (optional OpenH264 or Media Foundation; patent caveat). | src:Devolutions/IronRDP |
| 20 | xterm.js throughput 5–35 MB/s; flow-control guide [V] | **Confirmed** (plus a 50 MB write-buffer discard limit and HIGH ≤ 500 KB advice). | src:xtermjs.org flowcontrol.md |
| 21 | xterm.js buffers cost about 12 bytes per cell [M] | **Confirmed** (3 × Uint32). | src:xterm.js `BufferLine.ts` |
| 22 | Chromium caps live WebGL contexts at about 16 [M] | **Unverified.** | — |
| 23 | WebKitGTK DMABUF/NVIDIA failures; WebGL fallback advised [V] | **Confirmed**, with one correction: the page names Wayland Error 71 and resize crashes, and does not mention X11 blank windows specifically. | web:v2.tauri.app linux-graphics |
| 24 | `wry` `build_as_child` works on macOS, Windows and Linux X11 only [V] | **Confirmed.** | src:wry README |
| 25 | OpenSSH session channel window is 2 MiB [M] | **Confirmed** (`CHAN_SES_WINDOW_DEFAULT = 64 × 32 KiB`). | src:openssh-portable `channels.h` (OpenSSH 10.6) |
| 26 | OpenSSH `sftp` defaults: 64 outstanding requests of 32 KiB [M] | **Confirmed** (`DEFAULT_NUM_REQUESTS 64`, `DEFAULT_COPY_BUFLEN 32768`). | src:`sftp.c` |
| 27 | `limits@openssh.com` max read about 255 KiB [M] | **Confirmed** (`SFTP_MAX_READ_LENGTH = 256 KiB − 1024`). | src:`sftp-server.c`, `sftp-common.h` |
| 28 | Bundle current `conpty.dll` + `OpenConsole.exe` (MIT) as other terminals do [M] | **Confirmed**: official MIT NuGet (x86/x64/ARM64, Win10 17763+); alacritty_terminal loads `conpty.dll` if present. | src:microsoft/terminal nuspec; src:alacritty conpty.rs |
| 29 | In-box conhost is the throughput/correctness bottleneck on Win10/early Win11 [M] | **Unverified** (needs the Windows benchmark in P1). | — |
| 30 | portable-pty's blocking reader implies a thread per PTY [M] | **Confirmed** for the reader API. Note `as_raw_fd()` on Unix allows a reactor. | src:wezterm `pty/src/lib.rs` |
| 31 | Slint is GPL-3.0 / royalty-free / commercial [M] | **Confirmed**, with the restrictive royalty-free terms detailed in §2.2. | crates.io; Slint LICENSES |
| 32 | Qt LGPL-3.0 dynamic-linking obligations [M via §2.5] | **Confirmed.** | web:qt.io LGPL obligations |
| 33 | iced powers COSMIC incl. an `alacritty_terminal` terminal; a11y mostly in System76's fork [M] | **Confirmed** for cosmic-term (GPL-3.0-only, alacritty_terminal 0.26) and for "no AccessKit in upstream iced". | src:pop-os/cosmic-term; src:iced `Cargo.toml` |
| 34 | egui has AccessKit built in [M] | **Confirmed.** | src:egui `crates/egui/Cargo.toml` |
| 35 | gpui-component library exists [M] | **Confirmed**, renamed **gpui-kit** 0.11.0 (Apache-2.0). It depends on `gpui-pre`, a single-owner snapshot of Zed's gpui. | crates.io; src:longbridge/gpui-kit |
| 36 | `nucleo` is MPL-2.0 [M] | **Confirmed.** No release since 2024-04-02. | crates.io |
| 37 | mosh has no reusable library and is GPL-3.0 [M] | **GPL-3.0 confirmed.** "No reusable library" not checked. | gh |
| 38 | mimalloc is MIT [§4.9] | **Confirmed.** Windows-heap contention and jemalloc ARM64 claims **unverified**. | crates.io |
| 39 | Zed for Windows stable 2025-10-15, DX11 + DirectWrite [V] | Not re-checked (accepted from PERF-001). | — |
| 40 | Typometer platform support; Wayland forbids global injection/capture [M] | Typometer **unverified**. On Wayland, portals for RemoteDesktop/InputCapture/ScreenCast exist (see PLATFORM_GAPS §1). | web:xdg-desktop-portal API reference |

**Claims that turned out wrong:** #2 (GPUI accessibility), #3 (GPUI Vulkan-only on Linux) and #13 (russh lacks GSSAPI/X11/sk). All three now favour option B, but none has been exercised. They move from "missing" to "present, untested" in the bake-off (P4e, P1 NOGPU, P5 auth matrix).

## 5. Open items (still unverified; owner of the check)

1. Whether Windows WARP and Linux llvmpipe meet the NOGPU budget under GPUI (P1).
2. Linking libghostty-vt into `*-pc-windows-msvc`: the prebuilt zips are windows-gnu (P0).
3. russh: flow-control semantics under flood, and interop for GSSAPI, X11 and `sk-` keys via agent (P5).
4. russh-sftp pipelining depth and `limits@openssh.com` (P5).
5. Chromium WebGL context cap; in-box conhost performance; libssh2 SFTP speed; Typometer support (only if option A or the relevant path is still alive).
6. XQuartz license text; X410 terms; Windows in-box OpenSSH version per build; Apple notarization requirements (needs web access; next research pass).
7. Headless-Linux keychain behaviour of keyring-core stores (M04 vault card).
