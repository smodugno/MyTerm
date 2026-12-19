# MobaXterm feature matrix (T1.1)

**Research date:** 2026-11-27 · **Task card:** M01 T1.1 · **Machine-readable fragment:** `docs/research/data/mobaxterm_features.toml`

## Versions found

| Channel | Version | Date | Where |
|---|---|---|---|
| Current stable (Home, Portable + Installer) | **26.6** | 2026-10-25 | download-home-edition.html changelog |
| Previous stable | 26.5 | 2026-09-11 | download-home-edition.html ("previous stable" links) |
| Preview | **26.6_Preview2** | 2026-10-08 | preview.html |

The preview page is **stale**: 26.6_Preview2 came out before stable 26.6, and its headline items (64-bit RDP engine, in-terminal IME composition window) shipped in stable 26.6. No newer preview is published. download.html (the edition comparison page) shows no version number. MobaXterm is Windows-only. The changelog says macOS/Linux users run it under Wine, PlayOnMac or CrossOver (v20.4, v21.0).

**Editions (download.html, license.html):** Home is free (one user per copy, no deployment or redistribution across a company). Professional costs USD 69 / EUR 49 per user excluding tax and includes 12 months of updates, a lifetime right to use, deployment inside a company, the Customizer and professional support. Since v4.0 the Customizer is licensed per user and per device. Documented Home limits: **12 saved sessions, 2 SSH tunnels, 4 macros, 360 s run time for the TFTP/NFS/Cron daemons**. Pro-only items: custom startup message and logo, a modifiable profile script, removal of games/screensaver/tools, "enhanced security settings", and unlimited daemon run time.

## Sources consulted

All pages were fetched as HTML text on 2026-11-27. No binaries were downloaded or run.

| URL | Status | Used for |
|---|---|---|
| https://mobaxterm.mobatek.net/ | 200 | Positioning, key features, portable edition |
| https://mobaxterm.mobatek.net/features.html | 200 | 18 headline features (no edition split) |
| https://mobaxterm.mobatek.net/documentation.html | 200 | Full manual: interface, global settings, per-session settings, shortcuts, CLI switches, FAQ (anchors `#1_2` … `#6_8`) |
| https://mobaxterm.mobatek.net/download.html | 200 | Home vs Pro comparison table, limits, pricing |
| https://mobaxterm.mobatek.net/download-home-edition.html | 200 | Current version and **complete changelog 26.6 → 1.x** (the richest source; version cited per row) |
| https://mobaxterm.mobatek.net/plugins.html | 200 | 43 official plugins, plugin format |
| https://mobaxterm.mobatek.net/preview.html | 200 | Preview build and its changelog |
| https://mobaxterm.mobatek.net/license.html | 200 | Home licence terms. The Pro T&C PDF linked there was not read (PDF; download.html already covers the Pro terms we need) |
| https://mobaxterm.mobatek.net/demo.html | 200 | Embedded video only, no text content |
| https://mobaxterm.mobatek.net/customizer.html | **404** | Guessed URL, not linked from the site. The Customizer was documented from the two blog posts below instead |
| https://blog.mobatek.net/ | 200 | Index of the 11 posts (blog has no pagination: `/page/2/` returns **404**) |
| https://blog.mobatek.net/post/mobaxterm-use-smartcards/ | 200 | Smart-card SSH auth (2026-10-07) |
| https://blog.mobatek.net/post/mobaxterm-import-csv/ | 200 | CSV session import (2026-03-03) |
| https://blog.mobatek.net/post/configure-shared-sessions/ | 200 | Shared sessions (2024) |
| https://blog.mobatek.net/post/mobaxterm-restore-settings/ | 200 | Configuration export/import (2023) |
| https://blog.mobatek.net/post/ssh-tunnels-and-port-forwarding/ | 200 | MobaSSHTunnel, jump hosts for telnet/RDP/VNC |
| https://blog.mobatek.net/post/mobaxterm-configuration-settings/ | 200 | Hidden INI settings, SFTP tuning |
| https://blog.mobatek.net/post/secure-mobaxterm-for-your-company/ | 200 | Customizer security tab |
| https://blog.mobatek.net/post/customize-mobaxterm-for-professional-use/ | 200 | Customizer 7-step workflow, MSI/portable generation |
| https://blog.mobatek.net/post/mobaxterm-command-lines/ | 200 | Command-line switches |
| https://blog.mobatek.net/post/how-to-keep-X11-display-after-su-or-sudo/ | 200 | X11 forwarding after su/sudo |

## How to read the tables

- One row = one documented MobaXterm capability or a tight cluster of settings for one capability. Rows are paraphrased; nothing is copied verbatim.
- **Home/Pro:** "Home + Pro" means the feature is in both editions, even when Home has a numeric cap (the cap gets its own row). "Pro only" means only the Professional edition or its Customizer has it.
- **Source URL:** the page that documents the feature. "changelog vX.Y" means the entry in the changelog on download-home-edition.html, which gives the version that introduced or changed the feature.
- **Our feature ID:** an existing `docs/features.toml` ID, or a **new** ID (numbered from 101 per prefix, defined in the TOML fragment). "—" means won't do, with the reason given.
- **Proposed tier:** the existing tier for existing IDs (unchanged here; see the tier-review notes at the end), or the proposed tier for new IDs.
- **Platforms:** MobaXterm itself only runs on Windows. The column says how the capability maps onto macOS, Windows and Linux for MyTerm.

## Inventory by area

### 1. Product, editions, distribution and app shell

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 1 | Portable single-executable edition, runs from USB without admin rights | Home + Pro | [mobaxterm.mobatek.net/](https://mobaxterm.mobatek.net/) | APP-101 | P1 (new) | All three (AppImage, relocatable .app, zip) |
| 2 | Installer (MSI) edition alongside portable edition | Home + Pro | [mobaxterm.mobatek.net/download.html](https://mobaxterm.mobatek.net/download.html) | APP-102 | P0 (new) | All three; per-OS package formats |
| 3 | No background internet connections without consent | Home + Pro | [mobaxterm.mobatek.net/documentation.html#6_1](https://mobaxterm.mobatek.net/documentation.html#6_1) | APP-011 | P0 | All three |
| 4 | Updates only via manual 'Check for updates' menu entry (no automatic check) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#6_1](https://mobaxterm.mobatek.net/documentation.html#6_1) | UPD-001 | P0 | All three; we offer opt-in signed checks |
| 5 | Integrity check of bundled CygUtils archive before unpacking (CVE fix) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v26.5 | UPD-001 | P0 | All three (signed artifacts) |
| 6 | Home edition capped at 12 saved sessions (Pro unlimited) | Home + Pro | [mobaxterm.mobatek.net/download.html](https://mobaxterm.mobatek.net/download.html) | SESS-001 | P0 | All three; no cap in MyTerm |
| 7 | Configuration file location selectable (-i: local path, UNC share or HTTP URL); persistent home directory | Home + Pro | [mobaxterm.mobatek.net/documentation.html#6_7](https://mobaxterm.mobatek.net/documentation.html#6_7) | APP-103 | P1 (new) | All three |
| 8 | Automatic configuration backups (last 16 versions kept, verified writes) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v7.1, v9.2, v10.7 | APP-104 | P0 (new) | All three |
| 9 | Export/import whole configuration as one file (.mobaconf), selectable parts, optional password | Home + Pro | [blog.mobatek.net/post/mobaxterm-restore-settings/](https://blog.mobatek.net/post/mobaxterm-restore-settings/) | SESS-007 | P0 | All three |
| 10 | Reset entire configuration or selected defaults | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v21.0 | APP-007 | P0 | All three |
| 11 | Allow/disallow multiple instances; -newtab reuses running instance | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v10.0 | APP-105 | P1 (new) | macOS enforces single app instance natively |
| 12 | Debug log file (-log) and Customizer option to disable it | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_4](https://mobaxterm.mobatek.net/documentation.html#5_4) | APP-106 | P1 (new) | All three |
| 13 | Dark/light UI theme (native controls), tab style options | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v12.4, v21.3 | APP-002 | P0 | All three |
| 14 | Icon themes (Flat / Crystal) and skins | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v10.0 | APP-002 | P0 | All three; one curated icon set, no skins |
| 15 | Interface scaling (-dpi switch, larger UI elements), per-monitor DPI handling | Home + Pro | [mobaxterm.mobatek.net/documentation.html#6_7](https://mobaxterm.mobatek.net/documentation.html#6_7) | APP-001 | P0 | All three; macOS Retina, Windows per-monitor v2, Linux fractional scaling |
| 16 | Compact mode to maximise terminal area | Home + Pro | [mobaxterm.mobatek.net/documentation.html#6_7](https://mobaxterm.mobatek.net/documentation.html#6_7) | APP-003 | P0 | All three |
| 17 | Fullscreen (F11); fullscreen a tab across all monitors | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_3](https://mobaxterm.mobatek.net/documentation.html#5_3) · also changelog v24.2 | APP-001 | P0 | macOS native fullscreen Spaces differ |
| 18 | Detach tab to its own window, reattach, 'stay on top', real fullscreen | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_1](https://mobaxterm.mobatek.net/documentation.html#2_1) | APP-001 | P0 | All three |
| 19 | Minimise to system tray, global show/hide hotkey (Ctrl+M), start hidden (-hideterm) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_3](https://mobaxterm.mobatek.net/documentation.html#5_3) | APP-107 | P2 (new) | Linux tray/Wayland hotkeys limited |
| 20 | Home tab with recent sessions and quick search | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v8.0 | SESS-002 | P0 | All three |
| 21 | Recover sessions that were open in the previous instance | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v9.4 | WS-001 | P0 | All three |
| 22 | Embedded help/documentation (-doc, Ctrl+Shift+H, Quick-connect 'Help') | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_4](https://mobaxterm.mobatek.net/documentation.html#5_4) · also changelog v26.0 | APP-108 | P1 (new) | All three |
| 23 | Explorer context menu 'Start MobaXterm here' and edit/compare files from Explorer (-installshellext) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_1](https://mobaxterm.mobatek.net/documentation.html#3_1) · also changelog v21.4 | APP-109 | P1 (new) | Windows Explorer; macOS Finder Services; Linux Nautilus/Dolphin |
| 24 | macOS/Linux use only through Wine/PlayOnMac/CrossOver (Windows-only product) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v20.4, v21.0 | APP-001 | P0 | Native on all three is our core differentiator |

### 2. Credentials and password management

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 25 | Store session passwords protected by a master password (Home since v20.0) | Home + Pro | [mobaxterm.mobatek.net/download.html](https://mobaxterm.mobatek.net/download.html) | VAULT-002 | P0 | All three; OS keychain first (VAULT-001), vault file opt-in |
| 26 | Manage stored passwords (view/copy/delete entries) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_1](https://mobaxterm.mobatek.net/documentation.html#3_1) · also changelog v10.4 | VAULT-001 | P0 | All three |
| 27 | Remember master password on this computer; Windows Hello identity confirmation | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v20.0, v25.4 | VAULT-003 | P0 | Touch ID (macOS), Windows Hello, polkit/fprintd (Linux) |
| 28 | Throttling after repeated wrong master passwords | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v23.4 | VAULT-003 | P0 | All three |
| 29 | Shared named credentials reused by several sessions | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v8.0, v23.4 | VAULT-101 | P0 (new) | All three |
| 30 | Save SSH key passphrases and proxy passwords in the vault | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v8.1, v22.1 | VAULT-001 | P0 | All three |

### 3. Terminal

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 31 | Tabbed terminal: new/close/cycle/rename tabs | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_1](https://mobaxterm.mobatek.net/documentation.html#2_1) | TERM-003 | P0 | All three |
| 32 | Tab colours per tab or per session; pin tabs; close tabs left/right/inactive; new tab beside current; wheel-scroll tab bar | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v11.0, v22.3, v23.4, v24.3, v24.4 | TERM-003 | P0 | All three |
| 33 | Tab activity dot, modified-title colour, red title on disconnect | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_2](https://mobaxterm.mobatek.net/documentation.html#3_2) · also changelog v9.0 | TERM-003 | P0 | All three; glyphs not colour-only (UI_SPEC §9) |
| 34 | Split modes: 2 terminals (vertical/horizontal) or 4 terminals | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_1](https://mobaxterm.mobatek.net/documentation.html#2_1) | TERM-004 | P0 | All three; we do nested splits instead of fixed grids |
| 35 | PuTTY-based emulation with TrueColor, alt-screen toggle, mouse wheel/tmux scrolling, hollow cursor on blur | Home + Pro | [mobaxterm.mobatek.net/documentation.html#1_5](https://mobaxterm.mobatek.net/documentation.html#1_5) · also changelog v8.2, v8.3, v24.0, v26.0 | TERM-102 | P0 (new) | All three |
| 36 | Unicode 16 character widths; Nerd-font/powerline icon glyphs | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v21.0, v25.0 | TERM-019 | P0 | All three |
| 37 | Font choice and size, 3 bundled terminal fonts, ligatures toggle, forced antialiasing | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_2](https://mobaxterm.mobatek.net/documentation.html#3_2) · also changelog v8.2, v22.1 | TERM-019 | P0 | All three |
| 38 | Font zoom shortcuts, cols×rows resize tooltip, fixed rows/columns | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v8.0, v8.1, v8.3, v21.2 | TERM-103 | P0 (new) | All three |
| 39 | Colour schemes: customise, import/export themes, Monokai/Monochrome presets; bold-as-font/colour, blinking | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_2](https://mobaxterm.mobatek.net/documentation.html#3_2) · also changelog v9.1, v22.1 | APP-002 | P0 | All three |
| 40 | Charset per session/global incl. UTF-8 and 'use font encoding' | Home + Pro | [mobaxterm.mobatek.net/documentation.html#6_6](https://mobaxterm.mobatek.net/documentation.html#6_6) · also changelog v21.0 | TERM-016 | P0 | All three |
| 41 | Backspace sends ^H or ^? | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_9](https://mobaxterm.mobatek.net/documentation.html#4_9) | TERM-016 | P0 | All three |
| 42 | Terminal types (xterm, linux, Byobu, OpenVMS2 with PF1–PF4 keypad), answerback string, CR/LF on newline | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v9.0, v22.3, v24.0, v26.4 | TERM-016 | P0 | All three |
| 43 | Expert terminal settings (global and per session) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v24.0 | TERM-016 | P0 | All three |
| 44 | Ctrl+Alt acts as AltGr option; IME composition window inside the terminal | Home + Pro | [mobaxterm.mobatek.net/preview.html](https://mobaxterm.mobatek.net/preview.html) · also changelog v24.0, v26.6 | TERM-012 | P0 | IME per OS (TSF, NSTextInputClient, IBus/Fcitx) |
| 45 | Scrollback size per terminal (default 360 000 lines); clear scrollback | Home + Pro | [blog.mobatek.net/post/mobaxterm-configuration-settings/](https://blog.mobatek.net/post/mobaxterm-configuration-settings/) · also changelog v8.4, v24.0 | TERM-005 | P0 | All three |
| 46 | Scrollbar toggle; Shift+PgUp/PgDn/Home/End scrolling; configurable scroll modifier | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_2](https://mobaxterm.mobatek.net/documentation.html#3_2) | APP-009 | P0 | All three; Cmd on macOS |
| 47 | Find in terminal with inline highlight (Ctrl+Shift+F, find next) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_3](https://mobaxterm.mobatek.net/documentation.html#5_3) · also changelog v8.2 | TERM-006 | P0 | All three |
| 48 | Selection: configurable double-click delimiters, rectangular (Alt+drag / Ctrl+Alt+click) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#6_6](https://mobaxterm.mobatek.net/documentation.html#6_6) · also changelog v8.0, v24.0 | TERM-007 | P0 | Option+drag on macOS |
| 49 | Auto-copy on select (can be disabled), paste with right-click, Shift+Insert paste | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_2](https://mobaxterm.mobatek.net/documentation.html#3_2) · also changelog v11.0, v24.0 | TERM-007 | P0 | All three |
| 50 | Warn before pasting multiple lines; bracketed-paste toggle; paste dialog accepts Return | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_2](https://mobaxterm.mobatek.net/documentation.html#3_2) · also changelog v26.0, v26.3 | TERM-009 | P0 | All three |
| 51 | Malicious-paste detection: homographs, pipe-to-shell, profile redirects, unpack-to-root, zero-width spaces; editable preview | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v26.2 | SAFE-101 | P0 (new) | All three |
| 52 | Paste line delay for slow remote systems | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_9](https://mobaxterm.mobatek.net/documentation.html#4_9) · also changelog v9.2 | TERM-104 | P0 (new) | All three |
| 53 | Confirm terminal close while a command runs; telnet 'prevent closing while active' | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_2](https://mobaxterm.mobatek.net/documentation.html#3_2) | TERM-105 | P0 (new) | All three |
| 54 | Log terminal output to a directory (global/per session), raw .log + clean .txt, custom file names with variables | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_2](https://mobaxterm.mobatek.net/documentation.html#3_2) · also changelog v6.6, v8.0, v21.1 | TERM-014 | P0 | All three |
| 55 | Per-line timestamps in logs (ms precision); start/pause recording from context menu | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v10.0, v22.0, v25.4 | TERM-014 | P0 | All three |
| 56 | Save terminal text to file; print terminal output | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_3](https://mobaxterm.mobatek.net/documentation.html#5_3) · also changelog v21.2 | TERM-106 | P1 (new) | All three |
| 57 | Syntax highlighting presets (keywords, shell, Cisco/network, logs, Perl, SQL); URLs underlined | Home + Pro | [mobaxterm.mobatek.net/features.html](https://mobaxterm.mobatek.net/features.html) · also changelog v8.5, v9.2, v24.0 | TERM-015 | P0 | All three |
| 58 | Custom syntax-highlighting definition editor | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_2](https://mobaxterm.mobatek.net/documentation.html#3_2) · also changelog v9.2 | HL-001 | P1 | All three |
| 59 | Ctrl+click opens files, folders or URLs found in output; URL detection in prompts | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_2](https://mobaxterm.mobatek.net/documentation.html#2_2) · also changelog v11.0, v26.6 | TERM-107 | P0 (new) | Cmd+click on macOS |
| 60 | Read-only terminal toggle | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v21.3 | SAFE-002 | P0 | All three |
| 61 | Context menu reconfigures the running terminal (live terminal settings) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v8.0, v23.3 | TERM-108 | P1 (new) | All three |
| 62 | Bell sound / flash options | Home + Pro | [blog.mobatek.net/post/mobaxterm-configuration-settings/](https://blog.mobatek.net/post/mobaxterm-configuration-settings/) | TERM-109 | P0 (new) | All three |
| 63 | Separation line between commands in the local terminal | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_2](https://mobaxterm.mobatek.net/documentation.html#3_2) | TERM-010 | P0 | All three (OSC 133 marks) |
| 64 | Lock terminal title to session name; title-change flood protection (CVE-2021-28847) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_11](https://mobaxterm.mobatek.net/documentation.html#4_11) · also changelog v21.0 | TERM-110 | P1 (new) | All three |
| 65 | Reconnection message at session end with configurable reconnect/save/exit keys | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_11](https://mobaxterm.mobatek.net/documentation.html#4_11) · also changelog v22.2, v24.0 | SSH-012 | P0 | All three |
| 66 | Flicker-free main window option | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_4](https://mobaxterm.mobatek.net/documentation.html#3_4) | TERM-002 | P0 | N/A by design: damage-tracked GPU renderer |
| 67 | ZMODEM transfers inside the terminal (rz/sz) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v8.6 | XFER-101 | P1 (new) | All three |
| 68 | Quake-style popup terminal (Ctrl+Alt+M), floating option | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v10.0, v25.4 | TERM-101 | P2 (new) | Wayland global hotkey may be unavailable |

### 4. Keyboard shortcuts

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 69 | Tab navigation (Ctrl+Tab, Ctrl+Alt+Left/Right, Ctrl+Alt+F<n>) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_3](https://mobaxterm.mobatek.net/documentation.html#5_3) | APP-009 | P0 | macOS: Cmd-based defaults |
| 70 | Configurable app shortcuts (new terminal, close tab, split modes Ctrl+Alt+1–4, new session, sidebar, find, quick connect, detach, duplicate…) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_3](https://mobaxterm.mobatek.net/documentation.html#5_3) · also changelog v8.6, v20.3 | APP-009 | P0 | MobaXterm defaults steal Ctrl+Shift/Ctrl+Alt from terminal apps; ours use a Leader layer |
| 71 | Show/hide sidebar (Ctrl+Shift+B) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_3](https://mobaxterm.mobatek.net/documentation.html#5_3) | APP-003 | P0 | All three |
| 72 | Ctrl+Alt+End sends Ctrl+Alt+Del to RDP/VNC; Win key and Alt+Tab forwarding | Home + Pro | [mobaxterm.mobatek.net/documentation.html#6_4](https://mobaxterm.mobatek.net/documentation.html#6_4) · also changelog v21.5, v22.1 | PROTO-003 | P2 | All three (Cmd/Win key mapping on macOS) |

### 5. Local shells and Unix environment

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 73 | Local terminal with Cygwin-based Unix tools (bash, grep, awk, rsync…) | Home + Pro | [mobaxterm.mobatek.net/features.html](https://mobaxterm.mobatek.net/features.html) | — | won't do — we run the OS's own shells/WSL; shipping a Cygwin userland is out of scope and a patching burden | All three |
| 74 | Shell session types: Bash, ZSH, Cmd, PowerShell 5/7, WSL distros, external Bash (Git-Bash, MSYS2, Cygwin) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v11.0, v21.0, v22.0, v22.2 | TERM-001 | P0 | Windows has most variants; macOS/Linux: /etc/shells |
| 75 | Auto-detect external bash installs and WSL distributions; quick shell menu on tab bar | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v21.0, v22.0 | TERM-111 | P0 (new) | All three |
| 76 | Native WSL integration incl. GUI apps and WSL2 monitoring | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v11.0, v20.4 | TERM-001 | P0 | Windows only (WSLg handles GUI) |
| 77 | Append Windows PATH to the shell environment; run native Windows programs | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_2](https://mobaxterm.mobatek.net/documentation.html#3_2) | TERM-001 | P0 | Windows only concern |
| 78 | Cygwin helpers: open, cygpath, /drives, /registry, // UNC mounts, persistent root '/' folder | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_2](https://mobaxterm.mobatek.net/documentation.html#2_2) | — | won't do — Cygwin-specific; native shells already expose these | Windows only |
| 79 | Git-branch local prompt | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v12.0 | — | won't do — never rewrite the user's prompt; OSC 133/7 integration instead | All three |
| 80 | MobApt / apt-get package manager for Cygwin packages | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_4](https://mobaxterm.mobatek.net/documentation.html#2_4) · also changelog v7.2, v20.0 | — | won't do — OS package managers exist (winget, brew, apt) | Windows only |
| 81 | Run a shell script at startup / 'Custom shell script' bookmark; File/Folder session type | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_4](https://mobaxterm.mobatek.net/documentation.html#5_4) · also changelog v9.0, v20.3 | SESS-101 | P1 (new) | All three |
| 82 | Start CMD / PowerShell as administrator | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v8.0, v21.0 | TERM-112 | P2 (new) | Windows UAC; sudo on macOS/Linux |
| 83 | Docker / kubectl friendliness in local terminal (completion, TERM, DISPLAY) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v20.3 | TERM-001 | P0 | All three |
| 84 | Bundled extras: picture viewer, fdupes, mathomatic, MobaSwInfo/HwInfo/TaskList/KillTask | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_4](https://mobaxterm.mobatek.net/documentation.html#2_4) | — | won't do — OS utilities exist; not core to remote work | Windows only |
| 85 | Games (Simon Tatham puzzles, terminal games) and penguin screensaver | Home + Pro | [mobaxterm.mobatek.net/documentation.html#6_7](https://mobaxterm.mobatek.net/documentation.html#6_7) · also changelog v8.0, v20.3 | — | won't do — not a workstation feature; MobaXterm needs Pro to remove them | All three |

### 6. Session management

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 86 | Session types: SSH, Telnet, Rsh, XDMCP, RDP, VNC, FTP, SFTP, Serial, File, Shell, Browser, Mosh, AWS S3, WSL | Home + Pro | [mobaxterm.mobatek.net/documentation.html#1_2](https://mobaxterm.mobatek.net/documentation.html#1_2) | SESS-001 | P0 | All three (per-type rows below) |
| 87 | Every started session saved to the sidebar tree | Home + Pro | [mobaxterm.mobatek.net/features.html](https://mobaxterm.mobatek.net/features.html) | SESS-004 | P0 | All three; we save quick connects to Recent, not the tree |
| 88 | Folder tree: edit, delete, move, drag & drop, F2 rename, collapse all | Home + Pro | [mobaxterm.mobatek.net/documentation.html#1_2](https://mobaxterm.mobatek.net/documentation.html#1_2) · also changelog v10.5, v26.2 | SESS-002 | P0 | All three |
| 89 | Open all sessions in a folder at once | Home + Pro | [mobaxterm.mobatek.net/documentation.html#1_2](https://mobaxterm.mobatek.net/documentation.html#1_2) · also changelog v4.0 | SESS-102 | P1 (new) | All three |
| 90 | Desktop shortcut per session/group; session saved as a file that launches on double-click | Home + Pro | [mobaxterm.mobatek.net/documentation.html#1_2](https://mobaxterm.mobatek.net/documentation.html#1_2) | SESS-103 | P1 (new) | All three |
| 91 | Launch sessions from web pages (URL protocol handler, -installprotohandler) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_4](https://mobaxterm.mobatek.net/documentation.html#5_4) · also changelog v6.2 | SESS-004 | P0 | All three; confirm before connecting |
| 92 | Session comments, searchable from Quick connect | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v9.4 | SRCH-001 | P1 | All three |
| 93 | Quick connect bar: find saved sessions, completion menu | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v7.0, v26.0 | APP-004 | P0 | All three |
| 94 | Quick connect accepts live 'ssh user@host' style commands | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v26.0 | SESS-004 | P0 | All three |
| 95 | Open-session indicators in tree; click jumps to tab | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v26.1 | SESS-104 | P0 (new) | All three |
| 96 | Custom per-session icons (PNG/ICO/EXE import), kept on export/share | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v10.0, v22.0, v26.1 | SESS-105 | P2 (new) | All three |
| 97 | Copy settings from one session and paste onto a group | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v22.0 | SESS-002 | P0 | All three |
| 98 | User default presets for new sessions (save/edit) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v22.0 | SESS-002 | P0 | All three |
| 99 | Duplicate tab / session (Ctrl+Shift+U) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_3](https://mobaxterm.mobatek.net/documentation.html#5_3) · also changelog v26.6 | SESS-106 | P0 (new) | All three |
| 100 | 'Connect as…' right-click option on sessions | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v6.x | SSH-013 | P0 | All three |
| 101 | Ping host from session context menu (PingCmd INI) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v10.0, v24.1 | TOOL-001 | P1 | All three |
| 102 | Export sessions of a folder to a file / import into a folder | Home + Pro | [mobaxterm.mobatek.net/documentation.html#6_7](https://mobaxterm.mobatek.net/documentation.html#6_7) · also changelog v4.0 | SESS-007 | P0 | All three |
| 103 | Import PuTTY sessions incl. keys conversion, proxy settings and Teleport jump hosts | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v6.1, v25.1 | SESS-006 | P0 | Windows registry; PuTTY on Linux/macOS uses ~/.putty |
| 104 | Import SecureCRT sessions preserving folders | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v6.2, v6.6 | SESS-008 | P1 | All three |
| 105 | Import mRemoteNG, PuTTY CM, SuperPuTTY, Devolutions RDM, Exceed sessions | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v7.4, v7.7, v8.5, v10.4, v26.0 | SESS-107 | P1 (new) | All three |
| 106 | Import sessions from a CSV file with column auto-recognition and remapping | Home + Pro | [blog.mobatek.net/post/mobaxterm-import-csv/](https://blog.mobatek.net/post/mobaxterm-import-csv/) · also changelog v26.0 | SESS-007 | P0 | All three |
| 107 | Script converting a plain server list to sessions | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v8.1 | SESS-007 | P0 | All three |
| 108 | Shared sessions: share a folder as a .mxtsessions file; colleagues mount it in their tree | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_5](https://mobaxterm.mobatek.net/documentation.html#5_5) | SESS-003 | P0 | All three |
| 109 | Shared-session back ends: network folder, HTTP(S), FTP(S), SSH/SFTP; auto-refresh and update badge | Home + Pro | [blog.mobatek.net/post/configure-shared-sessions/](https://blog.mobatek.net/post/configure-shared-sessions/) · also changelog v23.1 | SESS-108 | P1 (new) | All three |
| 110 | Edit shared sessions in place when the folder is writable; advisory 'who can modify' list | Home + Pro | [blog.mobatek.net/post/configure-shared-sessions/](https://blog.mobatek.net/post/configure-shared-sessions/) · also changelog v23.1 | SESS-003 | P0 | All three; access control must come from the file system, as Mobatek also notes |
| 111 | Per-user credentials for shared sessions | Home + Pro | [blog.mobatek.net/post/configure-shared-sessions/](https://blog.mobatek.net/post/configure-shared-sessions/) | VAULT-101 | P0 (new) | All three |
| 112 | Start sessions/folders automatically at startup | Home + Pro | [mobaxterm.mobatek.net/documentation.html#1_2](https://mobaxterm.mobatek.net/documentation.html#1_2) · also changelog v4.0 | WS-001 | P0 | All three |
| 113 | Variables in paths and fields (%UserName%, %ComputerName%, %CurrentDrive%, _Username_) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v7.2, v21.0, v26.6 | SESS-109 | P1 (new) | All three |
| 114 | 'livesession' / 'createsession' commands to launch or create sessions from scripts | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v26.0 | API-001 | P2 | All three |

### 7. SSH

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 115 | SSH session: host, optional username, port; IPv4/IPv6 incl. link-local with adapter | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_1](https://mobaxterm.mobatek.net/documentation.html#4_1) · also changelog v10.4, v20.4 | SSH-001 | P0 | All three |
| 116 | Execute command after connect; keep session after command ends | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_1](https://mobaxterm.mobatek.net/documentation.html#4_1) | SSH-101 | P0 (new) | All three |
| 117 | Compression option | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_1](https://mobaxterm.mobatek.net/documentation.html#4_1) | SSH-102 | P1 (new) | All three |
| 118 | Adapt locales on remote server | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_1](https://mobaxterm.mobatek.net/documentation.html#4_1) | SSH-103 | P1 (new) | All three |
| 119 | SSH keepalive; workaround for 'connection reset by peer' on old servers | Home + Pro | [mobaxterm.mobatek.net/documentation.html#6_8](https://mobaxterm.mobatek.net/documentation.html#6_8) · also changelog v7.1, v12.0 | SSH-001 | P0 | All three |
| 120 | Private key auth: OpenSSH, PuTTY PPK v2/v3, SSH.com; RSA-SHA2, ECDSA, Ed25519 | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_1](https://mobaxterm.mobatek.net/documentation.html#4_1) · also changelog v8.0, v21.5 | SSH-004 | P0 | All three |
| 121 | MobaKeyGen graphical key generator/converter (PuTTYgen-based) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_1](https://mobaxterm.mobatek.net/documentation.html#5_1) · also changelog v8.0 | SSH-014 | P0 | All three |
| 122 | Keyboard-interactive / multi-line PAM prompts auto-detected; URLs in prompts detected | Home + Pro | [mobaxterm.mobatek.net/preview.html](https://mobaxterm.mobatek.net/preview.html) · also changelog v26.6 | SSH-003 | P0 | All three |
| 123 | Per-terminal event log with connection debug messages | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v8.1 | SSH-002 | P0 | All three |
| 124 | Pre-auth SSH banner display (can be disabled) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v8.2 | SSH-003 | P0 | All three |
| 125 | GSSAPI/Kerberos via native Windows SSPI or MIT Kerberos for SSH, browser, gateways, tunnels | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v6.1, v9.4 | SSH-016 | P0 | SSPI Windows; GSS.framework macOS; MIT/Heimdal Linux |
| 126 | Built-in agent MobAgent: load keys at startup, forwarding, confirm before each use | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v8.2, v21.5 | SSH-104 | P1 (new) | All three |
| 127 | Use external agents: Pageant, Windows OpenSSH agent, PuTTY-based agents, SK-SSH-Agent | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v6.6, v25.4, v26.1 | SSH-005 | P0 | All three (named pipe on Windows, socket elsewhere) |
| 128 | Agent auth and agent forwarding toggles per session | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v22.2 | SSH-017 | P0 | All three |
| 129 | OpenSSH certificates: CA-signed user key, separate cert file, host CA public key | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v21.1, v25.1 | SSH-006 | P0 | All three |
| 130 | Smart-card certificate auth via Microsoft CryptoAPI + smart-card manager (no FIDO / PKCS#11) | Home + Pro | [blog.mobatek.net/post/mobaxterm-use-smartcards/](https://blog.mobatek.net/post/mobaxterm-use-smartcards/) · also changelog v26.4 | SSH-105 | P1 (new) | PKCS#11 all three; CAPI/CNG Windows; CryptoTokenKit macOS |
| 131 | FIDO/sk keys only through external SK-SSH-Agent (not natively) | Home + Pro | [blog.mobatek.net/post/mobaxterm-use-smartcards/](https://blog.mobatek.net/post/mobaxterm-use-smartcards/) · also changelog v26.1 | SSH-007 | P0 | All three; native in MyTerm |
| 132 | Expert SSH settings: protocol version, sortable KEX/host-key/cipher lists, AES-GCM, hmac-sha2-512 | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v22.2, v23.2, v23.5 | SSH-106 | P0 (new) | All three |
| 133 | Post-quantum key exchange: NTRU Prime and ML-KEM | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v23.2, v25.2 | SSH-106 | P0 (new) | All three |
| 134 | Legacy algorithm opt-in (AllowLegacyAlgos INI), 'chokes on full KEXINIT', Cisco Winadj workaround | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v8.5, v9.0, v25.4 | SSH-015 | P0 | All three |
| 135 | Choice of SSH engine (new/legacy), later always new | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v21.5, v25.1 | SSH-016 | P0 | All three |
| 136 | Host-key checking: validate at first connection, fingerprint shown on change, several trusted keys per host | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v10.4, v22.1, v24.0 | SSH-008 | P0 | All three; MobaXterm FAQ advises deleting known_hosts on change |
| 137 | SSH gateway (jump host); multiple chained jump hosts; one transport shared by gateways/tunnels to same host | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_10](https://mobaxterm.mobatek.net/documentation.html#4_10) · also changelog v4.4, v12.0, v20.3 | SSH-009 | P0 | All three |
| 138 | SSH gateway also for Telnet, RDP and VNC sessions | Home + Pro | [blog.mobatek.net/post/ssh-tunnels-and-port-forwarding/](https://blog.mobatek.net/post/ssh-tunnels-and-port-forwarding/) · also changelog v7.2, v20.3 | TUN-101 | P1 (new) | All three |
| 139 | Proxies: SOCKS4/5, HTTP, telnet proxy; netcat/socat proxy command; 'Local' proxy command; saved proxy passwords | Home + Pro | [mobaxterm.mobatek.net/documentation.html#6_3](https://mobaxterm.mobatek.net/documentation.html#6_3) · also changelog v6.6, v22.1, v25.1 | SSH-010 | P0 | All three |
| 140 | Composite logins with square brackets (CyberArk), SCP forced for CyberArk, Teleport tsh compatibility | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v23.2, v24.2, v25.1, v26.1 | SSH-107 | P1 (new) | All three |
| 141 | X11 forwarding toggle per SSH session | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_1](https://mobaxterm.mobatek.net/documentation.html#4_1) | SSH-018 | P2 | Needs system X server (XQuartz/WSLg/VcXsrv/native) |
| 142 | Remote environment: start a full remote desktop (GNOME, KDE, LXDE, XFCE, MATE, i3…) over SSH | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_1](https://mobaxterm.mobatek.net/documentation.html#4_1) · also changelog v6.1, v9.1, v9.2 | SSH-018 | P2 | Needs system X server; P2 |
| 143 | Mosh session: host, SSH key, SSH port | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_8](https://mobaxterm.mobatek.net/documentation.html#4_8) | PROTO-002 | P1 | All three; Windows needs a bundled mosh-client build |

### 8. Other terminal protocols and serial

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 144 | Telnet session: host, optional username, port | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_2](https://mobaxterm.mobatek.net/documentation.html#4_2) | PROTO-001 | P1 | All three |
| 145 | Telnet options: send ^M on Return, force passive negotiation, keepalive | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v23.3 | PROTO-001 | P1 | All three |
| 146 | Rlogin and Rsh sessions; passwordless rsh setup | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_2](https://mobaxterm.mobatek.net/documentation.html#5_2) | PROTO-101 | P2 (new) | All three |
| 147 | XDMCP session: any/specific server, screen number, Numlock off, clipboard, shown in a tab | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_3](https://mobaxterm.mobatek.net/documentation.html#4_3) · also changelog v4.0, v4.5 | PROTO-102 | P2 (new) | Needs system X server |
| 148 | Serial session: COM port, speeds up to 230400 or custom, auto-detected ports | Home + Pro | [mobaxterm.mobatek.net/documentation.html#1_2](https://mobaxterm.mobatek.net/documentation.html#1_2) · also changelog v4.0, v7.4, v10.0, v11.1 | SER-001 | P0 | All three (COMx, /dev/tty.*, /dev/ttyUSB*) |
| 149 | Choose the COM port when the session starts (random USB adapter numbers) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v9.0 | SER-001 | P0 | All three |
| 150 | Named pipe instead of COM port (virtual COM / VM consoles) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v20.3 | SER-101 | P1 (new) | Named pipe Windows; Unix socket/pty macOS/Linux |
| 151 | Startup macro for SSH, Telnet, Rsh, Mosh, Serial and Shell sessions | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v9.0 | AUTO-001 | P1 | All three |

### 9. Files: SSH browser, SFTP, SCP, FTP, S3

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 152 | Graphical SSH browser opens automatically in sidebar on SSH login | Home + Pro | [mobaxterm.mobatek.net/features.html](https://mobaxterm.mobatek.net/features.html) | SFTP-003 | P0 | All three |
| 153 | SSH-browser protocol: none / SFTP / SCP enhanced / SCP legacy | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_1](https://mobaxterm.mobatek.net/documentation.html#4_1) · also changelog v8.4 | SFTP-002 | P0 | All three |
| 154 | SCP mode reuses the terminal connection (multiplexing); multiplexed for smart-card sessions | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v8.4, v26.4 | SSH-013 | P0 | All three |
| 155 | Follow SSH path (browser follows terminal cwd), default on, also when hidden or after macros | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_1](https://mobaxterm.mobatek.net/documentation.html#4_1) · also changelog v25.2, v26.0, v26.6 | SFTP-003 | P0 | All three; we use OSC 7, not prompt scraping |
| 156 | Choose SSH-browser location to show sessions and browser together | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v26.4 | SFTP-003 | P0 | All three |
| 157 | Drag & drop upload/download; paste files with Ctrl+V; multi-block transfers | Home + Pro | [mobaxterm.mobatek.net/features.html](https://mobaxterm.mobatek.net/features.html) · also changelog v22.3, v24.4 | XFER-001 | P0 | All three |
| 158 | SFTP throughput tuning (pipeline length, block sizes, SSH window) | Home + Pro | [blog.mobatek.net/post/mobaxterm-configuration-settings/](https://blog.mobatek.net/post/mobaxterm-configuration-settings/) · also changelog v7.0, v24.4 | SFTP-001 | P0 | All three; adaptive, no INI knobs needed |
| 159 | Preserve file dates during transfers | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v10.6 | XFER-001 | P0 | All three |
| 160 | Overwrite confirmation for uploads/downloads | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v26.4 | XFER-102 | P0 (new) | All three |
| 161 | Double-click remote file to edit; saved back automatically; modified-file confirmation | Home + Pro | [mobaxterm.mobatek.net/documentation.html#1_6](https://mobaxterm.mobatek.net/documentation.html#1_6) · also changelog v23.6 | SFTP-006 | P0 | All three |
| 162 | Default external text editor setting | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_1](https://mobaxterm.mobatek.net/documentation.html#3_1) | SFTP-006 | P0 | All three |
| 163 | Graphical permissions (chmod) editor for SSH/SFTP/SCP | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v9.2 | SFTP-004 | P0 | All three |
| 164 | Remember browsed folders per session; address-bar jump; keyboard navigation; F5 refresh; mouse back button | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v8.2, v9.0, v22.0, v23.2 | SFTP-004 | P0 | All three |
| 165 | SUDO mode in SSH browser (SCP only) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v9.4 | SFTP-101 | P1 (new) | All three |
| 166 | Open an SFTP session with the same parameters from an SSH session | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v26.4 | SFTP-003 | P0 | All three |
| 167 | Standalone SFTP session (dual pane local/remote), private key, drag into local subfolder | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_7](https://mobaxterm.mobatek.net/documentation.html#4_7) · also changelog v26.5 | SFTP-005 | P0 | All three |
| 168 | ASCII mode for SFTP and FTP transfers | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_6](https://mobaxterm.mobatek.net/documentation.html#4_6) | XFER-103 | P2 (new) | All three |
| 169 | FTP session: passive mode, FTPS, encrypted data channel, TLS 1.3, symlink detection, proxy | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_6](https://mobaxterm.mobatek.net/documentation.html#4_6) · also changelog v21.3, v22.0 | PROTO-006 | P2 | All three |
| 170 | AWS S3 session: browse buckets, SigV4, region auto-detection | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v10.4, v20.6, v24.0 | PROTO-007 | P2 | All three |
| 171 | Compare remote text files from SSH/SFTP/FTP/S3 browsers with MobaDiff | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v21.3 | EDIT-002 | P1 | All three |
| 172 | Picture viewer for images | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_4](https://mobaxterm.mobatek.net/documentation.html#2_4) | SFTP-004 | P0 | All three (preview pane) |

### 10. Editor and diff (MobaTextEditor, MobaDiff)

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 173 | MobaTextEditor: syntax highlighting, encodings detect/convert, .gz files, dark mode, print, HTML export | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_4](https://mobaxterm.mobatek.net/documentation.html#2_4) · also changelog v10.0, v20.3, v21.0, v21.3, v25.3 | EDIT-001 | P1 | All three |
| 174 | Editor productivity: autocomplete, move/copy line blocks, toggle comments, indent guides, same-word highlight, colour picker, recent files | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v25.3 | EDIT-001 | P1 | All three |
| 175 | Status-bar indicator when the file is edited on a remote server | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v25.3 | EDIT-001 | P1 | All three |
| 176 | Find in all files of a folder tree (MobaFind) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v25.3 | EDIT-101 | P1 (new) | All three |
| 177 | MobaDiff text compare: syntax, char-level, ignore timestamps, undo/redo, swap sides | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_4](https://mobaxterm.mobatek.net/documentation.html#2_4) · also changelog v21.3, v23.2, v26.1 | EDIT-002 | P1 | All three |
| 178 | MobaFoldersDiff / recursive folder compare with multi-select copy/delete | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_4](https://mobaxterm.mobatek.net/documentation.html#2_4) · also changelog v21.3, v22.0 | EDIT-102 | P2 (new) | All three |

### 11. Remote monitoring

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 179 | Remote monitoring bar under SSH terminal (CPU, RAM, network, disks, uptime, users), on by default | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v10.6, v25.2 | MON-001 | P2 | Remote Linux/BSD; WSL2 local |
| 180 | Choose monitored items; thresholds turn values orange/red; copy/save server info; NFS mounts; active connections | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v11.0, v20.4, v21.0, v22.2 | MON-001 | P2 | All three |

### 12. X11 server

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 181 | Embedded Xorg-based X server (multiwindow, windowed, fullscreen; DWM tabs, FVWM2/TWM) | Home + Pro | [mobaxterm.mobatek.net/features.html](https://mobaxterm.mobatek.net/features.html) | PROTO-005 | P2 | We detect system X (XQuartz, WSLg, VcXsrv, Xorg/Xwayland); none bundled |
| 182 | X server options: autostart at launch, OpenGL HW/SW/none, Composite, RandR, DirectDraw, Xorg version, DPI, monitor, display offset, keyboard | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_3](https://mobaxterm.mobatek.net/documentation.html#3_3) · also changelog v8.0, v12.0, v26.0 | PROTO-005 | P2 | Delegated to system X server |
| 183 | X11 clipboard integration modes (disabled / enabled / no copy-on-select) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_3](https://mobaxterm.mobatek.net/documentation.html#3_3) | PROTO-005 | P2 | Delegated to system X server |
| 184 | Auto DISPLAY setup, X status icon listing listening displays, -noX | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_3](https://mobaxterm.mobatek.net/documentation.html#2_3) · also changelog v21.0 | PROTO-005 | P2 | All three |
| 185 | X11 remote access control (restricted/full), force localhost, magic-cookie auth | Home + Pro | [mobaxterm.mobatek.net/documentation.html#3_3](https://mobaxterm.mobatek.net/documentation.html#3_3) · also changelog v20.4, v24.2 | SSH-018 | P2 | All three; untrusted forwarding default |
| 186 | Tip: keep X11 forwarding after su/sudo via xauth | Home + Pro | [blog.mobatek.net/post/how-to-keep-X11-display-after-su-or-sudo/](https://blog.mobatek.net/post/how-to-keep-X11-display-after-su-or-sudo/) | SSH-018 | P2 | All three (offer a one-click helper) |

### 13. Remote desktops: RDP, VNC, browser

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 187 | RDP session: host, port, user, console/admin, keyboard forwarding, enhanced graphics, 64-bit engine | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_4](https://mobaxterm.mobatek.net/documentation.html#4_4) · also changelog v26.6 | PROTO-003 | P2 | All three (FreeRDP/IronRDP-class engine) |
| 188 | RDP redirection: drives (selectable), printers, ports, clipboard, smart cards, microphone, audio, WebAuthn/Windows Hello | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_4](https://mobaxterm.mobatek.net/documentation.html#4_4) · also changelog v8.3, v20.4, v23.0, v25.2, v26.5 | PROTO-003 | P2 | Printer/WebAuthn redirection support varies on macOS/Linux |
| 189 | RDP security: CredSSP/NLA, Restricted Admin, Remote Credential Guard, PublicMode, authentication level, native/smart-card auth | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v9.1, v23.0, v24.2, v26.6 | PROTO-003 | P2 | Restricted Admin/RCG need Kerberos; Windows-first |
| 190 | RD Gateway with separate login and smart-card auth; redirection server name | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v24.2, v25.2 | PROTO-003 | P2 | All three |
| 191 | RDP display: multi-monitor, autoscale/DPI adaptation, zoom, colour depth, bandwidth auto-detect | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v20.4, v23.0, v24.2 | PROTO-003 | P2 | All three |
| 192 | RDP auto-reconnect and inline 'Reconnect' button (tunnel reconnected too) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v21.3, v24.2, v25.2 | PROTO-003 | P2 | All three |
| 193 | RDP with Azure Virtual Desktop web account | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v24.2 | PROTO-103 | P2 (new) | All three |
| 194 | Expert RDP settings window | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v24.2 | PROTO-003 | P2 | All three |
| 195 | VNC session with new engine: scaling, clipboard, keyboard shortcuts, Ctrl+wheel, IPv6 | Home + Pro | [mobaxterm.mobatek.net/documentation.html#4_5](https://mobaxterm.mobatek.net/documentation.html#4_5) · also changelog v10.5, v24.3, v26.5 | PROTO-004 | P2 | All three |
| 196 | VNC auth: Plain, SSL/TLS, X509, Unix login, Tight, SASL, UltraVNC, MsLogon2; encodings Tight/Hextile/RRE/TRLE | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v22.3, v26.5 | PROTO-004 | P2 | All three |
| 197 | VNC over SSL tunnel or SOCKS4/5/HTTP proxy; passwords keyed by host:port | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v22.3 | PROTO-004 | P2 | All three |
| 198 | Browser session (IE / IE7–11 emulation, Firefox/Chrome engines, Edge WebView2 with proxy) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v7.1, v9.0, v20.3, v23.0 | PROTO-008 | P2 | WebView2 / WKWebView / WebKitGTK; only if ADR approves |

### 14. Automation: macros and multi-execution

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 199 | Record terminal keystrokes as a macro and replay on other servers | Home + Pro | [mobaxterm.mobatek.net/features.html](https://mobaxterm.mobatek.net/features.html) · also changelog v6.0 | AUTO-001 | P1 | All three |
| 200 | Macro wait-for-pattern conditions, variables ($MobaDisplay, $MobaIP), keystroke delay, include other macros | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v9.0, v20.0, v25.4 | AUTO-001 | P1 | All three |
| 201 | Macro editor (typed text), duplicate, folders with drag & drop, empty macro, import/export | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v6.6, v9.0, v24.3, v25.1 | AUTO-001 | P1 | All three |
| 202 | Quick macro picker in terminal (Ctrl+Space / Alt+Space) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v20.3, v26.2 | APP-004 | P0 | All three |
| 203 | Macros encrypted with master password (recorded keystrokes may include secrets) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v20.3, v24.3 | AUTO-001 | P1 | All three; we refuse to record credentials |
| 204 | Home edition limited to 4 macros (Pro unlimited) | Home + Pro | [mobaxterm.mobatek.net/download.html](https://mobaxterm.mobatek.net/download.html) | AUTO-001 | P1 | All three; no cap |
| 205 | Graphical macros recording mouse and keyboard input | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v24.3 | — | won't do — blind replay of clicks on remote desktops is unsafe on PROD; revisit after PROTO-003 | All three |
| 206 | MultiExec: type into all terminals at once; choose terminals; sync scrolling; enable/disable all; single paste confirmation | Home + Pro | [mobaxterm.mobatek.net/documentation.html#1_3](https://mobaxterm.mobatek.net/documentation.html#1_3) · also changelog v8.2, v21.5, v24.2 | AUTO-003 | P1 | All three; ships after AUTO-002 with safeguards |

### 15. SSH tunnels (MobaSSHTunnel)

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 207 | Graphical tunnel builder: local, remote, dynamic (SOCKS) forwards, named tunnels, key auth | Home + Pro | [mobaxterm.mobatek.net/documentation.html#6_5](https://mobaxterm.mobatek.net/documentation.html#6_5) · also changelog v6.5, v6.6 | TUN-001 | P0 | All three; loopback by default |
| 208 | Tunnel autostart and auto-reconnect after network failure | Home + Pro | [blog.mobatek.net/post/ssh-tunnels-and-port-forwarding/](https://blog.mobatek.net/post/ssh-tunnels-and-port-forwarding/) · also changelog v7.4, v7.5 | TUN-001 | P0 | All three |
| 209 | Tunnel SSH via SOCKS/HTTP proxy, Pageant keys, IPv6, UNC key paths, ECDSA/Ed25519 | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v7.1, v8.2, v10.4, v12.0, v21.2 | TUN-001 | P0 | All three |
| 210 | Duplicate tunnel; drag to reorder tunnels | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v26.0, v26.2 | TUN-001 | P0 | All three |
| 211 | Home edition limited to 2 SSH tunnels (Pro unlimited) | Home + Pro | [mobaxterm.mobatek.net/download.html](https://mobaxterm.mobatek.net/download.html) | TUN-001 | P0 | All three; no cap |

### 16. Embedded network servers (Services)

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 212 | Services panel to start/stop light daemons from the toolbar | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_1](https://mobaxterm.mobatek.net/documentation.html#2_1) | SRV-001 | P2 | All three; off by default |
| 213 | TFTP server (buffer size; path-traversal fix CVE-2017-6805) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_1](https://mobaxterm.mobatek.net/documentation.html#2_1) · also changelog v6.0, v10.2, v23.4 | SRV-001 | P2 | All three (port 69 needs privileges on macOS/Linux) |
| 214 | HTTP server with directory browsing | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_1](https://mobaxterm.mobatek.net/documentation.html#2_1) · also changelog v6.0 | SRV-001 | P2 | All three |
| 215 | FTP server (root-escape fix) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_1](https://mobaxterm.mobatek.net/documentation.html#2_1) · also changelog v6.0, v10.4 | SRV-001 | P2 | All three; only if justified per UI_SPEC §8 |
| 216 | SSH/SFTP server | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_1](https://mobaxterm.mobatek.net/documentation.html#2_1) · also changelog v6.1 | SRV-101 | P2 (new) | All three |
| 217 | Telnet server (password auth added after CVE-2017-15376) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_1](https://mobaxterm.mobatek.net/documentation.html#2_1) · also changelog v6.1, v10.5 | — | won't do — clear-text remote shell into the user's workstation | All three |
| 218 | VNC server (share the local desktop) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v6.3 | — | won't do — OS screen sharing exists; large attack surface | All three |
| 219 | NFS server | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v6.3 | — | won't do — niche; OS nfsd exists; no auth model | All three |
| 220 | Iperf server | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v9.4 | TOOL-001 | P1 | All three (iperf3 client/server in toolbox) |
| 221 | Cron service and crontab | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v7.2 | — | won't do — OS schedulers exist; scheduled runs belong to API-001 later | All three |
| 222 | Clear-text service start warning; per-connection confirmation for telnet/FTP services | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v10.5 | SRV-001 | P2 | All three |
| 223 | Home edition: TFTP, NFS and Cron stop after 360 s (Pro unlimited) | Home + Pro | [mobaxterm.mobatek.net/download.html](https://mobaxterm.mobatek.net/download.html) | SRV-001 | P2 | All three; we use explicit user-set auto-stop instead |

### 17. Network tools

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 224 | Network scanner (hosts with listening services, MAC vendor lookup) | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v7.0, v26.0 | TOOL-101 | P2 (new) | All three |
| 225 | Ports scanner for one host | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v7.0 | TOOL-101 | P2 (new) | All three |
| 226 | TCPCapture packet capture (adapter choice, run as another user) | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_3](https://mobaxterm.mobatek.net/documentation.html#2_3) · also changelog v11.1, v21.0 | TOOL-102 | P2 (new) | Npcap (Windows), BPF (macOS), libpcap caps (Linux) |
| 227 | MobaListPorts: list open local ports with state | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_3](https://mobaxterm.mobatek.net/documentation.html#2_3) | TOOL-103 | P1 (new) | All three |
| 228 | Wake-on-LAN magic packet | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v21.2 | TOOL-001 | P1 | All three |
| 229 | Command-line net tools: httping, iperf, curl, wget, rsync, dig/host/nslookup, nc | Home + Pro | [mobaxterm.mobatek.net/documentation.html#2_3](https://mobaxterm.mobatek.net/documentation.html#2_3) | TOOL-001 | P1 | All three (GUI equivalents; CLIs come from the OS) |

### 18. Plugins and extensibility

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 230 | Plugins (.mxt3 zip of binaries) placed beside the executable; 43 official plugins (Git, Python, Perl, Emacs, X3270…) | Home + Pro | [mobaxterm.mobatek.net/plugins.html](https://mobaxterm.mobatek.net/plugins.html) | PLUG-001 | P2 | Different concept: ours is capability-based, isolated |
| 231 | createplugin command to build own plugins | Home + Pro | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v23.3 | PLUG-001 | P2 | All three |
| 232 | X3270 IBM 3270 terminal emulator (plugin) | Home + Pro | [mobaxterm.mobatek.net/plugins.html](https://mobaxterm.mobatek.net/plugins.html) | PLUG-001 | P2 | All three; not in core (mainframe 3270 out of scope), third-party plugin candidate |

### 19. Command-line options

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 233 | -bookmark, -newtab, -exec, -runmacro, -openfolder, -exitwhendone, script file argument | Home + Pro | [blog.mobatek.net/post/mobaxterm-command-lines/](https://blog.mobatek.net/post/mobaxterm-command-lines/) · also changelog v26.0 | API-101 | P1 (new) | All three |
| 234 | -i <ini> configuration path; -justunpack for read-only GPO installs | Home + Pro | [mobaxterm.mobatek.net/documentation.html#6_7](https://mobaxterm.mobatek.net/documentation.html#6_7) · also changelog v10.6 | APP-103 | P1 (new) | All three |
| 235 | -config, -shortcuts, -doc open settings / shortcut editor / help | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_4](https://mobaxterm.mobatek.net/documentation.html#5_4) | APP-007 | P0 | All three |
| 236 | -edit, -compfiles, -compfolders, -picview start embedded tools | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_4](https://mobaxterm.mobatek.net/documentation.html#5_4) | EDIT-002 | P1 | All three |
| 237 | -installshellext, -installprotohandler | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_4](https://mobaxterm.mobatek.net/documentation.html#5_4) | APP-109 | P1 (new) | All three |
| 238 | -hideterm, -noX, -dpi, -log, -nomultitaskbar | Home + Pro | [mobaxterm.mobatek.net/documentation.html#5_4](https://mobaxterm.mobatek.net/documentation.html#5_4) · also changelog v9.1 | APP-107 | P2 (new) | All three |

### 20. Professional customisation and deployment (Customizer)

| # | MobaXterm feature (paraphrased) | Home/Pro | Source URL | Our feature ID | Proposed tier | macOS / Windows / Linux notes |
|---|---|---|---|---|---|---|
| 239 | Custom startup banner/welcome message and logo (incl. semi-transparent PNG) | Pro only | [blog.mobatek.net/post/customize-mobaxterm-for-professional-use/](https://blog.mobatek.net/post/customize-mobaxterm-for-professional-use/) · also changelog v24.4 | ENT-101 | P2 (new) | All three |
| 240 | Modify the default profile script (/etc/profile) | Pro only | [blog.mobatek.net/post/customize-mobaxterm-for-professional-use/](https://blog.mobatek.net/post/customize-mobaxterm-for-professional-use/) | — | won't do — Cygwin-environment specific; managed shell defaults via ENT-001 | All three |
| 241 | Remove games, screensaver and unwanted tools | Pro only | [mobaxterm.mobatek.net/download.html](https://mobaxterm.mobatek.net/download.html) | POL-001 | P1 | All three (we ship none of them anyway) |
| 242 | Security settings: disable servers, packet capture, network/port scanners, list-ports, admin prompt, WoL, MobApt, monitoring, tunnels, tools, macros | Pro only | [blog.mobatek.net/post/secure-mobaxterm-for-your-company/](https://blog.mobatek.net/post/secure-mobaxterm-for-your-company/) · also changelog v6.6, v9.4, v22.2, v23.0, v23.3, v24.3 | POL-001 | P1 | All three |
| 243 | Disable protocols/session types (telnet, rlogin, rsh, FTP, XDMCP, VNC, SSH, serial, browser, shell, WSL, S3, SFTP, Mosh, local terminals) | Pro only | [blog.mobatek.net/post/secure-mobaxterm-for-your-company/](https://blog.mobatek.net/post/secure-mobaxterm-for-your-company/) · also changelog v4.0, v10.6, v23.5, v26.5 | POL-001 | P1 | All three |
| 244 | Password policy: disable saving, force master password, minimum complexity, disallow 'remember' | Pro only | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v4.0, v9.4, v23.1, v23.2 | POL-001 | P1 | All three |
| 245 | Force log files for every terminal session | Pro only | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v21.5 | POL-001 | P1 | All three |
| 246 | X11 policies: disable server/autostart/remote access, force local access control | Pro only | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v12.2, v20.4, v24.1, v24.4 | POL-001 | P1 | All three |
| 247 | Default security presets; disable settings changes; disable RDP reconnect | Pro only | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v4.0, v22.2 | POL-001 | P1 | All three |
| 248 | Pre-defined sessions embedded in the build (no passwords), shared sessions path, custom icons | Pro only | [blog.mobatek.net/post/customize-mobaxterm-for-professional-use/](https://blog.mobatek.net/post/customize-mobaxterm-for-professional-use/) · also changelog v25.3, v26.1 | SESS-003 | P0 | All three (linked folder delivered by ENT-001) |
| 249 | Default presets for new sessions, default editor, home/root paths (relative/absolute), 64-bit terminal choice | Pro only | [mobaxterm.mobatek.net/download-home-edition.html](https://mobaxterm.mobatek.net/download-home-edition.html) · changelog v7.2, v22.0, v23.0, v25.4 | ENT-001 | P2 | All three |
| 250 | Embed plugins (incl. 64-bit) in the generated package | Pro only | [blog.mobatek.net/post/customize-mobaxterm-for-professional-use/](https://blog.mobatek.net/post/customize-mobaxterm-for-professional-use/) · also changelog v21.0, v23.0 | PLUG-001 | P2 | All three |
| 251 | Generate MSI installer or portable exe; save/import customisation (.mxtpro); Customizer runs under Wine | Pro only | [blog.mobatek.net/post/customize-mobaxterm-for-professional-use/](https://blog.mobatek.net/post/customize-mobaxterm-for-professional-use/) · also changelog v10.1, v20.4, v21.0 | ENT-102 | P2 (new) | All three |
| 252 | Unlimited sessions, tunnels, macros and daemon run time; company deployment rights | Pro only | [mobaxterm.mobatek.net/download.html](https://mobaxterm.mobatek.net/download.html) | SESS-001 | P0 | All three; free for everyone |

## Summary counts

| Measure | Count |
|---|---|
| MobaXterm features inventoried (rows, 20 areas) | **252** |
| Mapped to an **existing** features.toml ID | **177** rows → 81 distinct existing IDs |
| Covered by a **new** ID | **63** rows → **57 new IDs** (P0 16 · P1 27 · P2 14) |
| Won't do (reason given, no ID) | **12** |
| Rows with a feature ID | 240 / 252 = **95.2 %** (gate ≥ 95 %) |
| Rows with a source URL and a tier decision | 252 / 252 = 100 % |
| Pro-only rows | 14 (all Customizer/deployment or the "unlimited" row) |

New P0 IDs to merge before the v1 freeze: APP-102 installers, APP-104 config backups, TERM-102 emulation baseline, TERM-103 font zoom/geometry, TERM-104 paste pacing, TERM-105 close guards, TERM-107 plain-text URL detection, TERM-109 bell, TERM-111 shell auto-detect, SAFE-101 paste risk analysis, SSH-101 startup command, SSH-106 algorithm ordering + post-quantum, SESS-104 open-state in tree, SESS-106 duplicate tab, VAULT-101 named credentials, XFER-102 transfer conflict policy.

Existing IDs with **no MobaXterm counterpart** (21, where MyTerm already plans to go further): APP-005, APP-006, APP-008, APP-010, UPD-002, TERM-008 (OSC 8), TERM-011 (OSC 7), TERM-013 (screen reader), TERM-017 (identity strip), TERM-018 (parser fuzzing), SSH-011 (OpenSSH config import), XFER-002 (verified transfers), TUN-002, SESS-005, SAFE-001 (production safety), AUTO-002 (run-on-N with diff), TOOL-002 (10 GB log viewer), APPL-001, INC-001, REC-001 (recording/replay), AI-001.

## Tier-review notes for T1.2 (no tiers changed here)

- **SSH-018 X11 forwarding (P2):** the X server is MobaXterm's headline feature (features.html, index), and many of its users (EDA, scientific, legacy Unix admins) rely on it. Forwarding to a *system* X server is cheap, so consider **P1** and keep PROTO-005 (detection/status) at P2.
- **PROTO-003 RDP (P2):** Mobatek put a lot of work into RDP in 24.2–26.6 (gateway, RCG, multi-monitor, 64-bit engine). RDP is likely a migration blocker for mixed Windows/Linux admins. Worth measuring demand in T1.3/T1.4.
- **MON-001 monitoring (P2):** MobaXterm turned it on by default in 25.2, so users will expect it after import. P2 is still fine if a minimal "CPU/RAM/disk under the terminal" view comes early.
- **SAFE-101 (new, P0):** MobaXterm Home already ships paste-risk analysis (26.2). Without it at v1 we would be behind on a safety feature.
- **SSH-105 smart cards (new, P1):** this is a concrete gap in MobaXterm (no PKCS#11/FIDO), and CAC/PIV users are common in government and defence. P1 is the minimum.

## Notable MobaXterm gaps and limitations to beat

1. **Windows-only.** macOS/Linux only through Wine or CrossOver (changelog v20.4). MyTerm is native on all three (APP-001).
2. **Paywalled caps and licence limits.** Home allows 12 sessions, 2 tunnels and 4 macros, and the daemons stop after 360 s (download.html). Company deployment needs Pro (license.html). MyTerm is free with no caps (ENGINEERING_RULES §3).
3. **Host-key change handling.** The official FAQ tells users to delete the whole `~/.ssh/known_hosts` when a host key changes (documentation.html#6_8). We stop hard and offer a per-host review/replace flow (SSH-008).
4. **Auth workarounds that weaken servers.** The FAQ suggests re-enabling `PasswordAuthentication` on the server so that the SSH browser and saved passwords work with keyboard-interactive servers (documentation.html#6_8). With our auth broker and shared transport, the user signs in once per connection (SSH-013).
5. **File browser follows the terminal by guessing.** "Follow SSH path" is labelled experimental and fails on old Unix systems (documentation.html#4_1). We bind the browser to an explicit identity and track the path via OSC 7 (SFTP-003, TERM-011).
6. **Smart cards: CryptoAPI only.** FIDO and PKCS certificates are not supported (blog, 2026-10-07). We cover native FIDO/sk keys (SSH-007) and PKCS#11/PIV on every OS (SSH-105).
7. **History of server-side CVEs.** Fixes include TFTP path traversal (CVE-2017-6805, v10.2), FTP root escape (v10.4), the unauthenticated telnet server (CVE-2017-15376, v10.5), a title-flood DoS (CVE-2021-28847, v21.0) and a CygUtils tamper check (v26.5). For us: servers off by default and bound to loopback (SRV-001), parser fuzzing (TERM-018), signed artifacts (UPD-001).
8. **The X server listens on all network interfaces.** "Full" access mode lets remote clients snoop keystrokes (documentation.html#3_3, #6_2). We use the system X server, untrusted forwarding by default, and loopback listeners.
9. **Shortcut collisions.** Defaults sit in Ctrl+Shift / Ctrl+Alt (documentation.html#5_3), and Ctrl+Space opens the macro picker (v20.3), which clashes with Emacs set-mark. Our model lets the terminal own Ctrl keys, with a Leader layer (APP-009).
10. **Fixed split layouts.** Only 1, 2 or 4 terminals (documentation.html#1_3). We do arbitrary nested splits (TERM-004).
11. **Automation limits.** `-bookmark` only reaches top-level bookmarks (documentation.html#5_4). MultiExec is live broadcast only, with no preview, canary or per-host diff. Macros record raw keystrokes, including typed secrets, which are then encrypted (v20.3). We plan API-101 path-addressable sessions, AUTO-002 run-on-N with preview and diff, and AUTO-001 without credential recording.
12. **Shared sessions have advisory permissions only.** Mobatek's own blog says the editor list is not security. We use read-only linked sources, signed or pinned (SESS-003, SESS-108).
13. **Monolithic INI config.** Sessions, settings and secrets live in one file, with zip backups (v7.1). We use a TOML tree, linked folders and secrets only in the OS keychain (SESS-003, VAULT-001).
14. **Hard-to-read logs.** The FAQ says raw logs contain escape sequences (documentation.html#6_7). There is no session recording or replay and no transfer checksum verification. We cover these with TERM-014, REC-001 and XFER-002.
15. **Policy needs a rebuild.** Pro customisation means regenerating a custom exe/MSI per change (blog: customize). We use a policy file plus OS-native managed config, with no rebuild and no paid edition (POL-001, ENT-001).
16. **Serial basics are thin in the docs.** Only port, speed and named-pipe options are documented. Parity, flow control, RFC 2217/serial-over-TCP and vendor presets are not. SER-001 already targets vendor presets. T1.2 should consider an RFC 2217 requirement, which is not listed here because MobaXterm does not document it.
