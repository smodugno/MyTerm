# Platform Gaps (T1.4)

Status: research output for M01 / T1.4, collected 2026-11-27. These are per-platform limitations that constrain the architecture, the bake-off, CI and packaging.
Labels and source codes are the same as in `DEPENDENCY_EVALUATION.md`: **verified (source)** or **unverified**. "Impact" is an engineering reading, not a measurement.
Nothing in this file has been tested on a real machine yet. Every platform is **not verified** in the sense of the engineering rules (ENGINEERING_RULES §10).

## 1. Linux: Wayland and X11

| Gap | Evidence | Impact on MyTerm | Mitigation |
|---|---|---|---|
| No client-positioned child windows on Wayland; `wry::build_as_child` works on X11 only | verified (src:tauri-apps/wry README) | Option C (native terminal + child webview) is not implementable on Wayland; option A must use `build_gtk` | Option C stays struck |
| WebKitGTK + NVIDIA: blank/white windows, flicker, resize crashes, Wayland "Error 71"; WebGL2 may silently be software-rendered; renderer string masked | verified (web:v2.tauri.app/develop/debug/linux-graphics) | Option A has an unpredictable GPU path on Linux | Penalise option A on Linux in the bake-off; keep a non-WebGL renderer if A wins |
| Wayland gives a client no global key injection or screen capture. Portals exist (Remote Desktop, Input Capture, ScreenCast, Global Shortcuts, Clipboard, Secret, ...) | portal list verified (web:flatpak.github.io/xdg-desktop-portal API reference). "No global injection/capture without a portal" is unverified as a statement, but follows from the Wayland security model | Typometer-style tier-2 latency tests can't run on Wayland. Global hotkeys (quake-style dropdown) need the GlobalShortcuts portal; support varies by compositor (unverified) | Tier-1 internal traces + tier-3 hardware rig on Wayland (PERF-001 §5.3); global hotkey is optional per compositor |
| GPUI's Linux backend: Wayland (with wlr and KDE plasma protocols) and X11 feature flags; renders via wgpu (Vulkan or GL) | verified (src:zed `crates/gpui_linux/Cargo.toml`, `crates/gpui_wgpu`) | Both display servers are covered upstream. The GL path is what makes llvmpipe (no GPU) plausible | NOGPU gate in P1 on Wayland and X11 |
| IME on Wayland (text-input-v3) vs X11 (XIM/IBus/fcitx5) behaves differently per stack | unverified (PERF-001 R5) | Pre-edit and candidate-window placement bugs | P4c IME matrix |
| WebKitGTK 4.1 / GTK3 under Tauri | verified (src:wry `Cargo.toml`); the RustSec "GTK3 unmaintained" advisories were **withdrawn** 2026-08-14 (verified, RustSec) | Low: no RustSec blocker today | — |

## 2. Linux: sandboxed packaging (Flatpak, Snap)

| Gap | Evidence | Impact | Mitigation |
|---|---|---|---|
| Flatpak apps have no device nodes by default. Device access comes from `--device=dri\|kvm\|shm\|input\|usb\|all`; serial ports are not named on the page, so `/dev/ttyUSB*`/`ttyACM*` need `--device=all`, which also exposes webcams etc. | verified (web:docs.flatpak.org/sandbox-permissions) | The serial console needs the broadest device permission | Ship Flatpak with `--device=all` and document why, or make native packages (deb/rpm/AppImage) the primary Linux channel |
| No network by default; `--share=network` also exposes host services on abstract Unix sockets | verified (same) | Needed anyway for SSH | `--share=network` |
| SSH agent: `--socket=ssh-auth` exposes `$SSH_AUTH_SOCK` | verified (same) | Required for agent auth | Include it |
| Local shells inside Flatpak run in the sandbox, not on the host. Host shells need `flatpak-spawn --host` via `--talk-name=org.freedesktop.Flatpak`, which effectively disables the sandbox | unverified (the sandbox-permissions page does not mention `flatpak-spawn`; it does warn that broad bus access "is a security risk") | A terminal in Flatpak is nearly useless without host-spawn, and host-spawn means the sandbox no longer protects anything | Treat Flatpak as a convenience channel with host-spawn and say so plainly in docs; prefer native packages |
| Keychain inside Flatpak goes through the Secret portal / Secret Service | portal exists (verified, portal API list); behaviour with keyring-core stores unverified | Vault backend selection differs per packaging | Test in M04 |
| Snap confinement (classic vs strict) for PTY/serial | unverified | Strict confinement likely blocks host shells | Classic confinement or no Snap |
| `serialport` default feature pulls `libudev` (C) | verified (src:serialport-rs `Cargo.toml`) | Extra system dependency; awkward for musl/static builds | `default-features = false` + our own sysfs enumeration if needed |

## 3. Linux: headless and remote sessions

| Gap | Evidence | Impact | Mitigation |
|---|---|---|---|
| With no Secret Service daemon on the session bus (SSH-into-box, minimal WM, some kiosk/VDI images), the dbus/zbus keyring stores have nothing to talk to. `linux-keyutils-keyring-store` exists as an alternative | store crates verified (crates.io); runtime behaviour and keyutils persistence unverified | The engineering rules forbid a plaintext fallback, so secrets can't be saved there | UI states "no OS keychain available: secrets will be asked each time"; offer keyutils for the session only, if M04 confirms its semantics |
| GPU-less VMs (llvmpipe/lavapipe) | GPUI GL path verified in source; performance unverified | NOGPU budget is a v1.0 requirement | P1 NOGPU gate |

## 4. macOS

| Gap | Evidence | Impact | Mitigation |
|---|---|---|---|
| Gatekeeper: apps outside the App Store must be Developer ID-signed and notarized (hardened runtime, stapled ticket), or users get blocking dialogs. A Developer ID requires the paid Apple Developer Program | **unverified** (the Apple page did not render for automated fetch) | **Owner gate: costs money** (ENGINEERING_RULES §8). Unsigned builds also add first-launch delay (PERF-001 §4.8) | Keep "Pending owner action: Apple Developer account". Until then, document `xattr`/right-click-Open for testers |
| App Translocation: an app launched from a quarantined download location runs from a randomised read-only path until the user moves it | unverified (from memory) | The self-updater can't replace the bundle in place; relative paths to helpers break | Updater detects translocation and asks the user to move the app to /Applications; never write next to the bundle |
| Local Network privacy prompt (macOS 15+) on first connection to LAN hosts | unverified (from memory) | First SSH to a 10.x/192.168.x host may trigger a system prompt; denial silently breaks LAN connections | Add `NSLocalNetworkUsageDescription`; detect the error and explain |
| GPUI custom surfaces are macOS-only (`CVPixelBuffer`) | verified (src:zed `elements/surface.rs`) | Not a gap on macOS. It is the gap on Win/Linux for RDP/VNC frames | P4d |
| XQuartz is the only practical X server; it is a separate install. Latest 2.8.6 (2026-07-14) | release verified (gh); license unverified | X11 forwarding on macOS depends on a third-party install | Detect `/Applications/Utilities/XQuartz.app` and `DISPLAY`; show setup help |
| macOS Intel (x86_64) remains a target | Intel GitHub runners `macos-15-intel`, `macos-26-intel` exist (verified, docs.github.com) | Tier-2 build/functional CI possible | — |

## 5. Windows

| Gap | Evidence | Impact | Mitigation |
|---|---|---|---|
| ConPTY (`CreatePseudoConsole`) requires Windows 10 1809 / Server 2019; its I/O handles are "currently restricted to synchronous I/O" | verified (web:learn.microsoft.com/windows/console/createpseudoconsole) | Minimum OS = Win10 1809. One blocking thread per PTY (PERF-001 §4.6) | Declare minimum Windows 10 1809 (practically: supported Windows 10 22H2 / 11) |
| In-box conhost behind ConPTY varies by Windows build | performance claim unverified | Throughput/correctness differ per user | Bundle the MIT `Microsoft.Windows.Console.ConPTY` NuGet (`conpty.dll` + `OpenConsole.exe`, x86/x64/ARM64, Win10 17763+), verified (src:microsoft/terminal nuspec). Load it from next to our exe, as alacritty_terminal does (verified) |
| No ControlMaster in Win32-OpenSSH (issue #1328 open since 2019) | verified (gh issues) | The OpenSSH-process fallback can't share a connection between the terminal and SFTP on Windows | One process per channel on Windows, or russh for multiplexing |
| Win32-OpenSSH GitHub releases are all labelled Preview/Beta (latest 10.4.0.0p1-Preview, 2026-10-20); the in-box version per Windows build is unknown | releases verified (gh); in-box version unverified | `ssh.exe` behaviour (GSSAPI, FIDO, config parsing) differs by machine | Detect version at runtime; feature-gate the fallback per version |
| No built-in X server for native apps. WSLg (MIT) serves Linux GUI apps inside WSL on Windows 11 and updated Windows 10 | verified (src:microsoft/wslg README) | X11 forwarding from a native Windows SSH session needs VcXsrv (GPL-3.0, separate install) or X410 (proprietary, unverified) | Detect and link; don't bundle (DEPENDENCY_EVALUATION §3) |
| mosh has no native Windows build in upstream docs (WSL only) | verified (README read) | mosh on Windows = via WSL or not at all | P2 feature; WSL-backed |
| ARM64: aws-lc-sys on `aarch64-pc-windows-msvc` needs **clang-cl**; x64 needs NASM or prebuilt NASM objects | verified (src:aws/aws-lc-rs `book/src/requirements/windows.md`) | CI image must include the LLVM toolset | Use the GitHub `windows-11-arm` image with VS clang components, or `ring` on ARM64 if clang-cl is a problem |
| libghostty-vt prebuilt Windows zips are built with the `windows-gnu` ABI | verified (src:ghostty `PACKAGING-LIBGHOSTTY.md`) | Linking into an MSVC Rust binary is unproven; building from source needs Zig 0.17 on Windows | P0 six-target build check |
| SmartScreen reputation for unsigned installers; code-signing certificates cost money | unverified | First-run warnings; **owner gate (money)** | Pending owner action |
| Windows Terminal ConPTY NuGet ships with every WT release (stable 1.25.261109001 on 2026-11-11) | verified (gh releases) | Regular security updates to track | Renovate-style bump job |

## 6. CI: GitHub Actions runner availability

| Fact | Evidence |
|---|---|
| Hosted labels exist for Linux arm64 (`ubuntu-24.04-arm`, `ubuntu-22.04-arm`, `ubuntu-26.04-arm`), Windows arm64 (`windows-11-arm`, `windows-11-vs2026-arm`), macOS arm64 (`macos-15`, `macos-26`, `macos-latest`), macOS Intel (`macos-15-intel`, `macos-26-intel`) | verified (web:docs.github.com/actions/reference/runners/github-hosted-runners) |
| Standard hosted runners are free and unlimited on **public** repos. On **private** repos they draw from the account's included minutes, then bill per minute | verified (same) |
| The MyTerm repo is currently **private** (ENGINEERING_RULES §11), so all six-target CI consumes included minutes. macOS minutes are billed at a multiplier | private status from the project docs; multiplier **unverified** |
| Hosted runners have no real GPU: WARP / llvmpipe / paravirtual Metal, so latency and frame-time gates can't run there | PERF-001 §5.2; unverified here |

**Impact:** a full matrix (6 targets × PR) on a private repo can exceed free minutes. That is an owner gate under "anything costing money". Until the repo is public: Linux x64 on every PR, the full matrix nightly or on a label.

## 7. Cross-platform: GPU and accessibility

| Gap | Evidence | Impact |
|---|---|---|
| GPUI accessibility now exists upstream (AccessKit on all three OSes, merged 2026-05-27) | verified (src:zed) | The P4e screen-reader smoke test can test real adapters instead of expecting nothing |
| VNC (vnc-rs) rejects framebuffers > 3840×2160 or > 8192 px per axis | verified (src:HsuJv/vnc-rs README) | 5K/6K Mac screens and wide multi-monitor servers fail until patched |
| RDP H.264 decoding needs a patent-safe decoder per OS | verified that the IronRDP options exist (src:ironrdp-egfx README) | Windows: Media Foundation. macOS (VideoToolbox) and Linux (VA-API or Cisco OpenH264 binary) adapters are unverified |
