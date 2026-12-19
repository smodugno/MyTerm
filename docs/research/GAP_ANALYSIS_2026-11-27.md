# Gap analysis: MobaXterm parity, competitors, user requests, 2-week plan

- **Date:** 2026-11-27. Product-analyst pass. Desk research, no build or run.
- **Inputs:** `docs/ENGINEERING_RULES.md`, `ROADMAP.md`, `docs/research/{MOBAXTERM_FEATURE_MATRIX, COMPETITIVE_ANALYSIS, USER_PAIN_POINTS, MOBAXTERM_BUG_DATABASE, PLATFORM_GAPS}.md`, `docs/design/UI_SPEC.md`, `CHANGELOG.md`, the maintainer's task list, and `git log` up to `bdfa64d` (vault merge).
- **Status source:** `docs/features.toml` as of `bdfa64d`: 180 features, **0 implemented/verified, 23 partial, 157 planned**. So no row below says "done". **Missing** means there is no features.toml row.
- **Not a decision.** Tier changes and new IDs are proposals. The lead decides them and records them in the maintainer's decision log. features.toml was not edited.

## 0. Legend and sources

| Code | Meaning / URL |
|---|---|
| MX-F | https://mobaxterm.mobatek.net/features.html. Fetched 2026-11-27: 18 headline features (tabbed terminal, sessions, SFTP browser, X11 server, X extensions, multi-execution, embedded servers, embedded tools, XDMCP, RDP, SSH gateway, SSH tunnels, MobApt, text editor, macros, password management, syntax highlighting, Customizer) |
| MX-D#x | https://mobaxterm.mobatek.net/documentation.html#x_y. Fetched 2026-11-27: split = multitab / 2 terminals (vertical or horizontal) / 4 terminals (§1.3); MultiExec sends each keystroke to all terminals (§1.3); servers TFTP/HTTP/FTP/SSH-SFTP/Telnet (§2.1); master password and stored passwords (§3.1); shared sessions over folder/HTTP(S)/FTP(S)/SFTP (§5.5); portable single exe (§6.1); X server multiwindow/windowed/Fvwm, access Restricted/Full (§1.4, §3.3) |
| MX-CL vN | Changelog on https://mobaxterm.mobatek.net/download-home-edition.html. Fetched 2026-11-27: **current 26.6 (2026-10-25)**: 64-bit RDP engine, IME composition, PAM multi-line prompt and URL detection. 26.5: VNC upgrades, drag into local subfolders, Customizer can disable local terminals and the debug log. 26.4: smart-card SSH (CryptoAPI), open SFTP with the same SSH parameters, selectable browser location |
| MX-DL | https://mobaxterm.mobatek.net/download.html (Home caps: 12 sessions, 2 tunnels, 4 macros, 360 s daemons; per the matrix) |
| M#n | Row *n* of `MOBAXTERM_FEATURE_MATRIX.md`, which carries its own source URL |
| CA#n | Row *n* of `COMPETITIVE_ANALYSIS.md` §5 (steal-worthy ideas) |
| Owner | **E1** "MobaXterm structure (sessions sidebar, files panel)" · **E2** "cool ssh/connections manager" · **E3** "how connections are organized, password managers" · **E4** "split view and multi input" · **E5** "do not forget windows and linux" · **I** = only implied by "use all functionality from MobaXterm" |
| Rec | **P0 now** = in the 2-week plan (§4) · **P0** = v1.0, later · **P1** / **P2** · **won't do** (reason given) · ↑ / ↓ = proposed tier change |

## 1. MobaXterm parity table

### 1.1 Session types
| # | MobaXterm capability | Src | MyTerm ID: status (tier) | Owner | Rec | Note |
|---|---|---|---|---|---|---|
| 1 | SSH session | MX-D#4_1 | SESS-001 partial · SESS-004 partial · SSH-001 planned (P0) | E2 | **P0 now** | Today: system OpenSSH. Native russh engine (`crates/ssh`) is on a feature branch, not merged |
| 2 | Telnet (+ ^M on Return, passive negotiation) | MX-D#1_2, M#144–145 | PROTO-001 planned (P0) | I | **P0 now** (WP-F) | Console servers and lab gear |
| 3 | Rlogin / Rsh | M#146 | PROTO-101 planned (P2) | I | P2 | Clear-text; disabled unless enabled |
| 4 | XDMCP | MX-F, M#147 | PROTO-102 planned (P2) | I | P2 | Launcher for the system X server only |
| 5 | RDP (gateway, multi-monitor, 64-bit engine 26.6) | MX-CL 26.6, M#187–194 | SESS-111 planned (P0) · PROTO-003 planned (P1) | I | P0 (system client) · P1 embedded | Migration blocker for mixed Windows shops |
| 6 | VNC | MX-CL 26.5, M#195–197 | SESS-111 (P0) · PROTO-004 planned (P2) | I | P2 embedded | System client until then |
| 7 | FTP / FTPS | M#169 | PROTO-006 planned (P2) | I | P2 | |
| 8 | Standalone SFTP (dual pane) | M#167 | SFTP-005 planned (P1) | E1 | P1 | |
| 9 | Serial (COM, custom baud, pick port at start, named pipe) | M#148–150 | SER-001 planned (P0) · SER-101 planned (P1) | I | **P0 now** (WP-F) | |
| 10 | Mosh | M#143 | PROTO-002 planned (P1) | I | P1 | Windows only through WSL (PLATFORM_GAPS §5) |
| 11 | AWS S3 | M#170 | PROTO-007 planned (P2) | I | P2 | |
| 12 | Local shell types: Bash, ZSH, Cmd, PowerShell 5/7, WSL, Git-Bash/MSYS2 | M#74–76 | TERM-001 partial · TERM-111 planned (P0) | E5 | **P0 now** (WP-I) | Only the macOS login shell runs today |
| 13 | File/Folder and custom-script sessions | M#81 | SESS-101 planned (P1) | I | P1 | |
| 14 | Browser session (IE/WebView2) | M#198 | PROTO-008 planned (P2) | I | **won't do** ↓ | An embedded browser is a large attack surface. Use the system browser through a SOCKS tunnel (TUN-001) |

### 1.2 Session management ("connections manager")
| # | MobaXterm capability | Src | MyTerm ID: status (tier) | Owner | Rec | Note |
|---|---|---|---|---|---|---|
| 15 | Sessions sidebar tree: folders, drag & drop, F2 rename | MX-D#1_2, M#88 | SESS-002 partial (P0) | E1 E3 | **P0 now** (WP-G) | Left to do: inheritance, bulk edit, tag filter |
| 16 | Unlimited sessions (Home capped at 12) | MX-DL | SESS-001 partial (P0) | E2 | **P0 now** | The 10k benchmark does not exist yet |
| 17 | Open-session dots, click jumps to the tab | MX-CL 26.1 | SESS-104 partial (P0) | E2 | P0 | |
| 18 | Open all sessions of a folder | M#89 | SESS-102 **planned** (P0) | E3 | P0 | CHANGELOG already ships folder "Open all". Status needs a refresh (§1.13) |
| 19 | Quick connect with completion, live `ssh user@host` | MX-CL 26.0 | SESS-004 partial · APP-004 planned (P0) | E2 | P0 | |
| 20 | Import MobaXterm / PuTTY / SecureCRT | M#103–104 | SESS-005, SESS-006, SESS-008 partial | E2 | P0 / P1 | Parsers and menus are done |
| 21 | Import mRemoteNG, SuperPuTTY, PuTTY CM, RDM, Exceed | M#105 | SESS-107 planned (P1) | I | P1 | |
| 22 | CSV import; export/import a folder; `.mobaconf` full export | M#102, M#106, M#9 | SESS-007 planned (P0) | E3 | **P0 now** (WP-G) | |
| 23 | Automatic config backups (last 16) | M#8 | APP-104 planned (P0) | I | **P0 now** (WP-G) | Data-integrity priority |
| 24 | Shared sessions (folder file; HTTP/FTP/SFTP back ends, auto-refresh) | MX-D#5_5, M#108–110 | SESS-003 planned (P0) · SESS-108 planned (P1) | E3 | P0 (export/import tree) · P1 linked | |
| 25 | Default presets for new sessions; copy settings onto a group | M#97–98 | SESS-002 (P0) | E3 | P0 | |
| 26 | Session comments, searchable | M#92 | SESS-002 (notes field exists) · SRCH-001 planned (P1) | E3 | P1 | |
| 27 | Recover previous sessions; autostart sessions | M#21, M#112 | WS-001 planned (P0) | I | P0 | |
| 28 | Custom session icons | M#96 | SESS-105 planned (P2) | I | P2 | |
| 29 | Desktop shortcut / session file | M#90 | SESS-103 planned (P1) | I | P1 | |
| 30 | Variables in fields (%UserName%…) | M#113 | SESS-109 planned (P1) | I | P1 | |
| 31 | URL protocol handler | M#91 | SESS-004 partial (P0) | I | P0 | Always show a confirm card (CVE-2019-13475 lesson) |
| 32 | Ping host from the session menu | M#101 | TOOL-001 planned (P1) | E2 | P1 | Plus **SESS-112 (new)** health column |

### 1.3 Credentials / password manager
| # | MobaXterm capability | Src | MyTerm ID: status (tier) | Owner | Rec | Note |
|---|---|---|---|---|---|---|
| 33 | Store passwords, master password | MX-D#3_1 | VAULT-001 partial (P0) · VAULT-002 planned (P1) | E3 | **P0 now** (WP-D) | Keychain only. The vault crate merged at `bdfa64d` but is not wired into the app |
| 34 | Manage stored passwords (view/delete) | M#26 | VAULT-001 · SSH-014 planned (P0) | E3 | **P0 now** (WP-D) | Credentials tool tab |
| 35 | Shared named credentials | MX-CL 8.0/23.4 | VAULT-101 partial (P0) | E3 | **P0 now** (WP-D) | Crate done; no picker yet |
| 36 | Key passphrases and proxy passwords in the vault | M#30 | VAULT-001 (P0) | E3 | P0 | |
| 37 | Windows Hello confirmation, remember master password, wrong-password throttling | M#27–28 | VAULT-003 planned (P1) | E3 | P1 | Touch ID / Hello / polkit |
| 38 | *(not in MobaXterm)* 1Password / Bitwarden / KeePassXC lookups | CA#2 | VAULT-102 planned (P1) | **E3** | **P0 now ↑** | The owner named password managers. It also beats MobaXterm here |

### 1.4 Terminal
| # | MobaXterm capability | Src | MyTerm ID: status (tier) | Owner | Rec | Note |
|---|---|---|---|---|---|---|
| 39 | **Split: 2 (vertical/horizontal) or 4 terminals** | MX-D#1_3 | TERM-004 planned (P0) | **E4** | **P0 now** (WP-A) | Nested splits plus 2/4 presets: **TERM-120 (new)** |
| 40 | Tabs: colours, pin, close others, activity dot | M#31–33 | TERM-003 partial (P0) | I | P0 | |
| 41 | Detach a tab to its own window; fullscreen | M#17–18 | APP-001 partial (P0) | I | P0 | |
| 42 | xterm emulation, truecolor, mouse, alt screen | M#35 | TERM-102 partial (P0) | I | P0 | |
| 43 | Fonts, ligatures, Unicode 16 widths | M#36–37 | TERM-019 planned (P0) | I | P0 | Wide characters already render (CHANGELOG) |
| 44 | Font zoom, cols×rows tooltip | M#38 | TERM-103 partial (P0) | I | P0 | |
| 45 | Colour schemes with import/export | M#39 | APP-002 planned (P0) | I | P0 | Scheme work is on a feature branch |
| 46 | Scrollback size; find in terminal | M#45, M#47 | TERM-005, TERM-006 planned (P0) | I | P0 | Search is on a feature branch |
| 47 | Selection, rectangular, auto-copy | M#48–49 | TERM-007 partial (P0) | I | P0 | |
| 48 | Multi-line paste warning; malicious-paste detection (26.2) | M#50–51 | TERM-009, SAFE-101 partial (P0) | I | P0 | |
| 49 | Paste line delay | M#52 | TERM-104 planned (P0) | I | **P0 now** (WP-F) | Needed for serial |
| 50 | Confirm close while a command runs | M#53 | TERM-105 planned (P0) | I | P0 | |
| 51 | Logging with timestamps and variables | M#54–55 | TERM-014 planned (P0) | I | P0 | |
| 52 | Save/print terminal text | M#56 | TERM-106 planned (P1) | I | P1 | |
| 53 | Syntax highlighting presets; custom editor | MX-F, M#57–58 | TERM-015 planned (P0) · HL-001 planned (P1) | I | P0 / P1 | |
| 54 | Ctrl+click URLs, paths | M#59 | TERM-107 planned (P0) | I | P0 | |
| 55 | Read-only terminal | M#60 | SAFE-002 planned (P0) | I | P0 | Also the broadcast exclusion (WP-B) |
| 56 | Live reconfiguration from the context menu | M#61 | TERM-108 planned (P1) | I | P1 | |
| 57 | Bell; title lock | M#62, M#64 | TERM-109 (P0) · TERM-110 (P1) planned | I | P0 / P1 | |
| 58 | Reconnect bar at session end | M#65 | SSH-012 planned (P0) | E2 | P0 | Add a reconnect hotkey (§3 #11) |
| 59 | ZMODEM | M#67 | XFER-101 planned (P1) | I | P1 | |
| 60 | Quake popup terminal | M#68 | TERM-101 planned (P1) | I | P1 | Wayland needs a portal |
| 61 | AltGr, IME inside the terminal (26.6) | MX-CL 26.6 | TERM-012 **planned** (P0) | I | P0 | macOS IME shipped in v0.2 (CHANGELOG). Status needs a refresh |
| 62 | Configurable shortcuts | M#70 | APP-009 planned (P0) | E5 | P0 | Ctrl+Shift on Windows/Linux has landed (CHANGELOG) |

### 1.5 SSH
| # | MobaXterm capability | Src | MyTerm ID: status (tier) | Owner | Rec | Note |
|---|---|---|---|---|---|---|
| 63 | Execute a command after connect; keep the session open | M#116 | SSH-101 planned (P0) | E2 | P0 | The editor already has a remote-command field |
| 64 | Compression; locale forwarding | M#117–118 | SSH-102, SSH-103 planned (P1) | I | P1 | The editor has a compression toggle |
| 65 | Keys: OpenSSH, PPK v2/v3 | M#120 | SSH-004 planned (P0) | E2 | **P0 now** (WP-C) | |
| 66 | MobaKeyGen key generator | M#121 | SSH-014 planned (P0) | E2 | P1 | **SSH-111 (new)**: generate and deploy |
| 67 | Keyboard-interactive / MFA, banners, PAM multi-line (26.6) | M#122, M#124 | SSH-003 planned (P0) | E2 | **P0 now** (WP-C) | In-pane auth cards |
| 68 | Per-terminal event log | M#123 | SSH-002 planned (P0) | E2 | P0 | |
| 69 | GSSAPI / Kerberos | M#125 | SSH-016, SSH-110 planned (P1) | I | P1 | |
| 70 | MobAgent built-in agent | M#126 | SSH-104 planned (P1) | I | P1 | |
| 71 | External agents (Pageant, Windows OpenSSH agent) | M#127 | SSH-005 planned (P0) | E5 | **P0 now** (WP-C) | Windows named pipe |
| 72 | Agent forwarding toggle | M#128 | SSH-017 planned (P0) | I | P0 | The editor has the toggle and warning |
| 73 | OpenSSH certificates; smart card (26.4); FIDO via agent | M#129–131 | SSH-006 (P0) · SSH-105 (P1) · SSH-007 (P0) planned | I | P0 / P1 | MobaXterm has no PKCS#11 or FIDO: a chance to beat it |
| 74 | Expert algorithm lists, post-quantum, legacy opt-in | M#132–134 | SSH-106, SSH-015 planned (P0) | I | P0 | |
| 75 | Host-key checking | M#136 | SSH-008 planned (P0) | E2 | **P0 now** (WP-C) | MobaXterm's FAQ says to delete known_hosts. We stop hard |
| 76 | Jump hosts, chained | M#137 | SSH-009 **planned** (P0) | E2 | **P0 now** (WP-C) | Works today through `ssh -J`; status is stale |
| 77 | SSH gateway for Telnet/RDP/VNC | M#138 | TUN-101 planned (P1) | I | P1 | |
| 78 | Proxies (SOCKS/HTTP/command) | M#139 | SSH-010 planned (P0) | I | P0 | |
| 79 | CyberArk / Teleport compatibility | M#140 | SSH-107 planned (P0) | I | P0 | |
| 80 | X11 forwarding toggle; remote desktop over SSH | M#141–142 | SSH-018 planned (P1) | I | P1 | Uses the system X server (row 102) |

### 1.6 SSH browser / files
| # | MobaXterm capability | Src | MyTerm ID: status (tier) | Owner | Rec | Note |
|---|---|---|---|---|---|---|
| 81 | Browser auto-opens beside the SSH terminal | MX-F, M#152 | SFTP-001 partial · SFTP-003 planned (P0) | **E1** | **P0 now** (WP-H) | Windows shows "needs built-in engine" until WP-C |
| 82 | SCP fallback modes | M#153 | SFTP-002 planned (P0) | I | P0 | |
| 83 | Follow the terminal path | M#155 | SFTP-003 · TERM-011 planned (P0) | E1 | **P0 now** (WP-H) | OSC 7 for the bound host only (REG-026) |
| 84 | Drag & drop, paste files, preserve dates | M#157, M#159 | XFER-001 **planned** (P0) | E1 | **P0 now** (WP-H) | Drag-and-drop upload and the queue strip shipped. Status is stale |
| 85 | Overwrite confirmation (26.4) | M#160 | XFER-102 planned (P0) | E1 | **P0 now** (WP-H) | |
| 86 | Double-click edit, auto save-back | M#161–162 | SFTP-006 planned (P0) | E1 | **P0 now** (WP-H) | MOBA-131/132 wrong-file saves |
| 87 | chmod editor, address bar, F5, remembered folders | M#163–164 | SFTP-004 **planned** (P0) | E1 | P0 | Breadcrumbs and editable path shipped. Status is stale |
| 88 | Open SFTP with the same SSH parameters (26.4); browser location | MX-CL 26.4 | SFTP-003 (P0) | E1 | P0 | |
| 89 | SUDO browsing | M#165 | SFTP-101 planned (P1) | I | P1 | |
| 90 | ASCII mode | M#168 | XFER-103 planned (P2) | I | P2 | |
| 91 | Throughput tuning | M#158 | SFTP-001 (P0) | I | P0 | Own pipelined engine (SSH_STACK_EVAL) |

### 1.7 Editor, diff, monitoring, X server
| # | MobaXterm capability | Src | MyTerm ID: status (tier) | Owner | Rec | Note |
|---|---|---|---|---|---|---|
| 92 | MobaTextEditor | MX-F, M#173–175 | EDIT-001 planned (P1) | I | P1 | External editor with safe save first (SFTP-006) |
| 93 | MobaFind (find in folder) | M#176 | EDIT-101 planned (P1) | I | P1 | |
| 94 | MobaDiff | M#177 | EDIT-002 planned (P1) | I | P1 | |
| 95 | MobaFoldersDiff | M#178 | EDIT-102 (P2) · SFTP-103 (P1) planned | I | P1 via SFTP-103 | Sync with dry-run beats a plain diff |
| 96 | Remote monitoring bar (on by default since 25.2) | M#179–180 | MON-001 planned (P2) | I | **P1 ↑** (minimal) | CPU/RAM/disk on the same transport, opt-in per session |
| 97 | Embedded Xorg X server (multiwindow, OpenGL, clipboard) | MX-F, MX-D#1_4 | PROTO-005 planned (P2, detection only) | I | **won't do (embedded)**; detection **P1 ↑** | XQuartz (macOS), WSLg/VcXsrv (Windows) and native X/XWayland (Linux) exist. MobaXterm's server has a "Full" mode open to the network (MX-D#3_3). Detect, show status and give setup help |
| 98 | X11 access control, magic cookie | M#185 | SSH-018 (P1) | I | P1 | Untrusted forwarding by default |

### 1.8 Automation
| # | MobaXterm capability | Src | MyTerm ID: status (tier) | Owner | Rec | Note |
|---|---|---|---|---|---|---|
| 99 | **MultiExec**: type into all terminals; choose terminals; sync scrolling | MX-F, MX-D#1_3, M#206 | AUTO-003 planned (P1) | **E4** | **P0 now ↑** (WP-B) | UI_SPEC §3 rule 9 says Run-on-N ships first, so the same package ships an AUTO-002 slice first |
| 100 | Run commands on N hosts | — | AUTO-002 planned (P1) | E4 | **P0 now ↑** (WP-B) | Preview, canary, per-host results |
| 101 | Macros: record/replay, wait-for, variables, editor; Ctrl+Space picker | MX-F, M#199–202 | AUTO-001 planned (P1) · APP-004 (P0) | I | P1 (stretch WP-K) | Home edition caps macros at 4 |
| 102 | Graphical (mouse) macros | M#205 | — | I | **won't do** | Blind clicks on remote desktops are unsafe |

### 1.9 Tunnels
| # | MobaXterm capability | Src | MyTerm ID: status (tier) | Owner | Rec | Note |
|---|---|---|---|---|---|---|
| 103 | MobaSSHTunnel: local/remote/dynamic, named, autostart, auto-reconnect, reorder | MX-F, M#207–211 | TUN-001 planned (P0) | E2 | **P0 now** (WP-E) | Home caps tunnels at 2; we have no cap (REG-050) |

### 1.10 Embedded servers ("Services")
| # | MobaXterm capability | Src | MyTerm ID: status (tier) | Owner | Rec | Note |
|---|---|---|---|---|---|---|
| 104 | TFTP, HTTP servers | MX-D#2_1, M#213–214 | SRV-001 planned (P2) | I | P2 | Off by default, loopback, auto-stop. TFTP matters for firmware pushes |
| 105 | FTP server | M#215 | SRV-001 (P2) | I | **won't do** | Clear-text. The SFTP server (row 106) covers the need |
| 106 | SSH/SFTP server | M#216 | SRV-101 planned (P2) | I | P2 | Key-only, ephemeral |
| 107 | Telnet, VNC, NFS, Cron servers | M#217–219, M#221 | — | I | **won't do** | Clear-text or unauthenticated attack surface (CVE-2017-15376); the OS already has these |
| 108 | Iperf server | M#220 | TOOL-001 (P1) | I | P1 | |

### 1.11 Network tools
| # | MobaXterm capability | Src | MyTerm ID: status (tier) | Owner | Rec | Note |
|---|---|---|---|---|---|---|
| 109 | Ping, DNS (dig/nslookup), WoL, curl/httping | M#228–229 | TOOL-001 planned (P1) | I | **P1 now** (WP-J, small and isolated) | |
| 110 | Network scanner, port scanner | M#224–225 | TOOL-101 planned (P2) | I | P2 | Single-host port test goes in TOOL-001 |
| 111 | TCPCapture | M#226 | TOOL-102 planned (P2) | I | P2 | |
| 112 | MobaListPorts | M#227 | TOOL-103 planned (P1) | I | P1 | Helps with tunnel conflicts |
| 113 | whois | none found in MX-D or MX-F | — | I | P2: add to TOOL-001 | MobaXterm whois support **not verified** |

### 1.12 Environment, extensibility, deployment, app shell
| # | MobaXterm capability | Src | MyTerm ID: status (tier) | Owner | Rec | Note |
|---|---|---|---|---|---|---|
| 114 | Cygwin userland, MobApt packages, /drives helpers, git prompt | MX-F, M#73, M#78–80 | — | I | **won't do** | Run the OS's own shells and package managers. TERM-111 detects WSL, Git-Bash and MSYS2 |
| 115 | Bundled extras, games, screensaver | M#84–85 | — | I | **won't do** | Not workstation features |
| 116 | Admin CMD/PowerShell | M#82 | TERM-112 planned (P2) | E5 | P2 | |
| 117 | Plugins (43), createplugin, X3270 | M#230–232 | PLUG-001 planned (P2) | I | P2 | |
| 118 | CLI switches (-bookmark, -newtab, -exec, -i) | M#233–234 | API-101 (P1) · APP-105 (P0) · APP-103 (P1) planned | I | P0 / P1 | |
| 119 | Customizer: banner/logo, disable features, password policy, forced logs, MSI/portable generation | M#239–251 | ENT-101 (P2) · POL-001 (P1) · ENT-102 (P2) · ENT-001 (P2) planned | I | P1 / P2 | Free, and no rebuild needed (policy file) |
| 120 | Portable edition | MX-D#6_1 | APP-101 planned (P1) | E5 | P1 | AppImage, zip, relocatable .app |
| 121 | Installer edition | M#2 | APP-102 partial (P0) | E5 | P0 | Signing is an owner gate (money) |
| 122 | Dark/light theme | M#13 | APP-002 planned (P0) | I | P0 | |
| 123 | Tray, global show/hide | M#19 | APP-107 planned (P2) | I | P2 | |
| 124 | Embedded help; Explorer integration | M#22–23 | APP-108, APP-109 planned (P1) | I | P1 | |
| 125 | Settings dialog, reset | M#10 | APP-007 planned (P0) | I | P0 | No settings UI exists yet. Many features need one |
| 126 | Windows only (Wine on macOS/Linux) | MX-CL v20.4/21.0 | APP-001 partial (P0) | **E5** | **P0 now** (WP-I) | Windows and Linux app builds exist only as a CI branch. **Not verified** on either OS |

### 1.13 Status drift: features.toml lags CHANGELOG (lead to verify, then update)
| ID | features.toml | Evidence of partial work | Suggested |
|---|---|---|---|
| TERM-012 | planned | v0.2: macOS input system, dead keys, IME pre-edit | partial (macOS) |
| SESS-102 | planned | Folder menu "Open all" (CHANGELOG, session actions) | partial (no confirm-above-N, no stagger) |
| SSH-009 | planned | Jump hosts in the editor and quick connect `-J` via system OpenSSH | partial (OpenSSH path) |
| SSH-101 / SSH-017 / SSH-102 | planned | Editor has remote command, agent forwarding (with warning) and compression | partial |
| XFER-001 | planned | Bounded FIFO transfer queue, cancel, 50-entry history, D&D upload | partial |
| SFTP-004 | planned | Breadcrumbs, editable path, sortable list, permissions column | partial |
| APP-009 | planned | Platform shortcut module, parse-every-binding test | partial |

## 2. Competitors: standout features and what to adopt

Adopt = **Y** (makes MyTerm better than MobaXterm), **=** (already planned), **N** (rejected; reason given).

| Competitor | Standout feature | Source | Adopt | features.toml |
|---|---|---|---|---|
| **SecureCRT 9.7** | Global credential sets referenced by sessions | [vandyke.com](https://www.vandyke.com/products/securecrt/) | = | VAULT-101 partial |
| | Python 3 / VBScript / JScript / Perl scripting + script recorder | same | Y (later) | AUTO-001 (recorder) · API-001 (P2) |
| | Button bar + dockable Command Manager | same | N as a bar (UI_SPEC §2 forbids a toolbar row) → Y as a snippets rail | AUTO-001 |
| | Tab groups, vertical/horizontal, to monitor one session while working in another | same | Y | TERM-003 (P1 part) · **TERM-120 new** |
| | Regex keyword highlighting | same | = | TERM-015 |
| | PIV/CAC certificate selection | same | = | SSH-105 (P1) |
| | Integrated SFTP (SecureFX shares sessions) | same | = | SFTP-001/005 |
| **Royal TS / TSX** | Credentials reused across connections and folders, with inheritance | [royalapps.com](https://royalapps.com/ts/win/features) | = | VAULT-101 + SESS-002 |
| | Share connection documents without personal credentials | same | = | SESS-003 |
| | Dynamic folders from external sources | same | = | SESS-110 (P2) |
| | Key-sequence / command tasks across connections, **VPN open/close tasks** | same | Y | AUTO-002 · **SESS-114 new** |
| | KeePass / LastPass credential sources | same | Y ↑ | VAULT-102 |
| | Secure gateway (SSH tunnelling) | same | = | TUN-101 |
| | Hyper-V, VMware, TeamViewer connection types | same | N | Out of scope (vendor consoles) |
| **Termius** | E2E-encrypted vault sync across devices; team vaults | [termius.com](https://termius.com/) | N | No cloud (ENGINEERING_RULES §3). Sync through the user's own folder or git (SESS-003) |
| | FIDO2 keys, Touch ID / Face ID / Windows Hello | same | = | SSH-007 · VAULT-003 |
| | Key generator | same | Y | **SSH-111 new** |
| | Real-time shared sessions ("multiplayer") | same | N (v1) | Needs a relay or listener. Conflicts with loopback-only and no-mandatory-cloud |
| | Snippets run on many hosts; saved targets; "Run in all tabs" | [docs.termius.com/terminal/snippets](https://docs.termius.com/terminal/snippets) | Y | AUTO-001 · AUTO-002 |
| | Split View of up to 16 terminals + broadcast input in split view | [termius.com/blog/broadcast-input](https://termius.com/blog/broadcast-input) (via search result) | Y | **TERM-120 new** · AUTO-003 |
| | IDE-style autocomplete | [termius.com](https://termius.com/) | N | UI_SPEC §16: no input editor in the keystroke path |
| **Tabby** | Nested split panes | [github.com/Eugeny/tabby](https://github.com/Eugeny/tabby) | = | TERM-004 |
| | Integrated serial terminal (hex I/O, auto-reconnect per CA#31) | same; CA#31 | Y | SER-001 (acceptance amendment, §5) |
| | Encrypted vault / keychain | same | = | VAULT-001 |
| | Plugins installed from Settings | same | = | PLUG-001 (P2) |
| | Zmodem; X11 + port forwarding | same | = | XFER-101 · SSH-018 · TUN-001 |
| **iTerm2** | Split panes with dimmed inactive panes | [iterm2.com/features](https://iterm2.com/features.html) | Y | TERM-004 (amendment) |
| | Hotkey window | same | = | TERM-101 |
| | **Paste history** | same | Y | **TERM-118 new** |
| | Instant replay | same | = | REC-001 (P2) |
| | Triggers (regex on output → action) | same | Y | AUTO-101 (P1) |
| | Shell integration (prompts, hosts, dirs) | same | = | TERM-010 · TERM-011 |
| | Password manager in the keychain | same | = | VAULT-001/101 |
| | Badges (user/host on the pane) | same | = | TERM-003 · TERM-017 |
| | Taggable, searchable profile database | same | Y | SESS-002 · **SESS-113 new** |
| | Captured output (regex-defined findings in a toolbelt) | same | Y (P2) | AUTO-101 |
| | tmux `-CC` control mode, survives disconnects | [iterm2.com tmux](https://iterm2.com/documentation-tmux-integration.html) | = | TERM-113 (P2) · SSH-108 (P1) |
| **Windows Terminal** | Panes: directional split, `auto`, swap, move pane to tab, toggle orientation, **zoom pane**, **read-only pane**, **duplicate pane** | [learn.microsoft.com panes](https://learn.microsoft.com/en-us/windows/terminal/panes) | Y | TERM-004 (amendment) · SAFE-002 |
| | Broadcast input to all panes in a tab (1.19) | [devblogs 1.19](https://devblogs.microsoft.com/commandline/windows-terminal-preview-1-19-release/) | Y | AUTO-003 |
| | Settings search + action editor (1.25); fragments | CA#25 | = | APP-007 · APP-009 |
| | Quake mode; mark mode; kitty keyboard; sync output | CA#18, CA#20, CA#24 | = | TERM-101 · TERM-117 · TERM-115 · TERM-114 |
| | SSH profile auto-generation | CA#26 | = | SSH-011 |
| **Warp** | Blocks (input + output grouped) | [warp.dev/all-features](https://www.warp.dev/all-features) | = (optional) | TERM-010 |
| | IDE input editor | same | N | UI_SPEC §16 |
| | Parameterised workflows | same | Y | AUTO-001 (variables) |
| | **Notebooks / runbooks** in the terminal | same | Y (P2) | **AUTO-106 new** |
| | Launch configurations (windows, panes, commands) | same | = | WS-001 |
| | Command palette | same | = | APP-004 |
| | Warp Drive cloud, AI, session sharing | same | N | No cloud; AI-001 off by default; sharing as Termius above |
| **Devolutions RDM** | Many entry types (RDP, SSH, VNC, Citrix, VMware…) | [devolutions.net features](https://devolutions.net/remote-desktop-manager/features/) | partly | SESS-111 · PROTO-003/004; Citrix/VMware N |
| | Credential injection (user never sees the secret) | same | = | SSH-013 auth broker + VAULT-101 |
| | RBAC, shared team vault | same | N | No team server (ENGINEERING_RULES §3); bring your own vault (VAULT-102) |
| | **Integrated VPN management** | same | Y (P2) | **SESS-114 new** |
| | Audits and reports | same | = | SAFE-102 (P1) |
| | MSI/GPO deployment, preset data source | CA §3.1 | = | ENT-001 · ENT-102 |
| **Xshell** | Compose pane | [netsarang.com/xshell](https://www.netsarang.com/en/xshell/) | Y | AUTO-102 (P1) |
| | Quick-command buttons | same | Y as a snippets rail | AUTO-001 |
| | Triggers; highlight rules | same | = | AUTO-101 · TERM-015 |
| | Scripts generated from terminal I/O | same | = | AUTO-001 |
| | Authentication profiles with bulk updates | same | = | VAULT-101 |
| | RDP in the same tabs | same | = | PROTO-003 |
| | Supply-chain lesson (ShadowPad 2017) | CA §3.1 | = | REL-001 |
| **WindTerm** | Sync input | [github.com/kingToolbox/WindTerm](https://github.com/kingToolbox/WindTerm) | Y | AUTO-003 |
| | Session and layout restore | same | = | WS-001 |
| | Focus mode | same | = | APP-003 (Focus chrome) |
| | **Lock screen** | same | Y (P2) | **APP-110 new** |
| | Free for commercial use, no limits | same | = | ENGINEERING_RULES §3 |
| | Lesson: post-login commands stored in plaintext (#3579) | CA §3.3 | = | APPL-001 + VAULT-101 |

Unverified: iTerm2's broadcast input and Xshell's "send to all sessions" exist in those products, but the fetched pages did not mention them, so they are not cited. The Warp synchronized-inputs doc URL returned 404.

## 3. User-requested features vs features.toml

Requests are from `USER_PAIN_POINTS.md` "Top requested features" (sources there) plus the owner's own requests (E1–E5).
| # | Request (evidence) | features.toml | Gap |
|---|---|---|---|
| 1 | Native macOS and Linux (Setapp; MOBA-140) + owner E5 | APP-001 partial, TERM-001 partial | **Windows and Linux app never run.** CI branch only. ConPTY, shell detection and packaging are missing (WP-I) |
| 2 | No caps (FileHorse, FitGap) | REG-050 in TUN-001, SESS-001 | None (design) |
| 3 | Import MobaXterm / PuTTY / SecureCRT (5 alternative trackers) | SESS-005/006/008 partial | MobaXterm **saved passwords** are never imported (by design). Users will have to re-enter them. Proposed **VAULT-103** (P2, vault review gate) |
| 4 | MultiExec / broadcast (Tabby #9321, motty #174, Submarine #226) + owner E4 | AUTO-003 planned **P1** | **Tier gap**: owner-explicit and a MobaXterm headline (MX-F). Propose P0 |
| 5 | SFTP browser follows the terminal without extra MFA (Submarine #226, NodeDesk #9) | SFTP-003, SSH-013 planned | ControlMaster gives one sign-in on macOS/Linux. **Windows has no ControlMaster** (PLATFORM_GAPS §5), so it needs WP-C |
| 6 | X server out of the box (Netcatty #4415, rmx #23, kero #269) | SSH-018 P1, PROTO-005 P2 | Detection and setup help are only P2. Propose P1 together with SSH-018 |
| 7 | Tunnel manager with start/stop and no-shell mode (Tabby #11905) | TUN-001 planned | Not started |
| 8 | RDP/VNC through jump hosts (cloudterm #15) | TUN-101 P1, SESS-111 P0 | Not started |
| 9 | SFTP through bastions / PAM (uniterm #1629; MOBA-042) | SSH-107 planned | Not started |
| 10 | Session tree right-click actions, "open terminal here", edit locally (Submarine #226, #72) | SESS-002 partial; SFTP-006 planned | **"Open terminal here" from the Files panel is missing** → **SFTP-105 new** |
| 11 | Quick-reconnect hotkey (sshyard #98) | SSH-012 (no hotkey in acceptance) | Acceptance amendment (§5) |
| 12 | Macros / snippets (Oxidal #33; 4-macro cap) | AUTO-001 P1 | Not started (stretch WP-K) |
| 13 | Serial in the same tabbed terminal (SuperConnectX #328) | SER-001 planned | Not started (WP-F) |
| 14 | FIDO2 via agent (ferry #243) | SSH-007 planned | Waits on WP-C |
| 15 | Owner E3 "password managers" | VAULT-102 planned **P1** | **Tier gap**. Propose P0 |
| 16 | Owner E4 "split view" | TERM-004 planned | Not started. MobaXterm-style 2/4 presets and an N-session tile view are missing (**TERM-120 new**) |
| 17 | Owner E2 "cool connections manager in 2027" | SESS-001/002 partial | **Missing**: connection health / last result in the tree (**SESS-112**) and saved searches or smart folders (**SESS-113**). Bulk edit and inheritance are not built |
| 18 | Pain points 1–20 (freezes, duplicate MFA, wrong host, secrets, RCE surface, integrity…) | All mapped to REG-001…059 and P0 IDs | No missing IDs. The gap is **implementation**: SSH-013, SFTP-003, XFER-002 and SSH-008 are all planned |

## 4. Recommended build order: next 2 weeks (2026-11-30 → 2026-12-11)

### 4.0 Pre-work by the lead (day 1–2, sequential, before parallel work)
`apps/desktop/src/workspace.rs` (2,718 lines) is the one file every UI package would touch. Shared docs (features.toml, CHANGELOG) already conflicted during today's merges.
| Step | Change | Why |
|---|---|---|
| WP-0.1 | Merge the in-flight branches: `crates/ssh` (russh), terminal search + scheme (`find_bar.rs`, `search.rs`, `palette.rs`), CI desktop on all OSes | Unblocks WP-C, WP-H and WP-I |
| WP-0.2 | Split `workspace.rs` into `workspace/{mod,sidebar,tabs,home,menus}.rs`, behaviour unchanged | Lets WP-A, WP-B and WP-G work in parallel |
| WP-0.3 | Add two extension points with no behaviour change: `InputRouter` hook in `terminal_view.rs` (key/paste → router → sink[s]) and a `ByteBackend` trait in `crates/terminal` (PTY today; serial/telnet/russh channels later) | WP-B and WP-F then add files and don't edit the core |
| WP-0.4 | Add `Kind::{Serial, Telnet}` + `serial: Option<SerialOptions>`, `telnet: Option<TelnetOptions>` to `crates/sessions` `Entry` | WP-F and WP-G would otherwise both edit `Entry` |
| WP-0.5 | Rule: only the lead edits `docs/features.toml`, `CHANGELOG.md`, the maintainer's task list, `docs/PROJECT_STATUS.md` and workspace `Cargo.toml` members. Work packages put status deltas in the PR body | Removes the most frequent merge conflicts |

### 4.1 Work packages
**Review gate** marks ENGINEERING_RULES §6: **M** = mandatory gate area (SSH, SFTP/transfer, vault, UI design, threat model, terminal engine); **L** = UI-design gate, light review of screenshots and flow.

| WP | Scope (feature IDs) | Owns files (exclusive) | Acceptance tests | Windows / Linux notes | Risk | Review | Start |
|---|---|---|---|---|---|---|---|
| **A Split view** | TERM-004 nested splits; zoom pane, swap, move pane to tab, duplicate pane, dim inactive (amendment); **TERM-120** 2/4/N tile presets | new `apps/desktop/src/panes.rs`, `workspace/tabs.rs`, binding table in `keys.rs` | TERM-004 acc 1–4 (≥4-level tree round-trips; directional focus; resize under vim/tmux/`yes` with no corruption, REG-005; closing gives space to the sibling). New: identity strip on **every** pane; Files panel shows the focused pane's binding and never another pane's; zoom never resizes other PTYs | ConPTY `ResizePseudoConsole` reflow differs: CI snapshot test. Default chords through the platform module (Ctrl+Shift on Win/Linux, ⌘ on macOS). Wayland fractional-scale hit-test | Med | **M** (UI design + terminal engine resize) | Day 3 |
| **B Multi-input** | AUTO-002 slice (Run-on-N: preview → canary → continue, per-host exit status), then AUTO-003 broadcast (scope: panes in a tab / selected tabs / tile view; sync scrolling) | new `apps/desktop/src/broadcast.rs`, `run_on_n.rs`; router sink from WP-0.3 | Bytes from one keystroke are identical in 3 local fixture panes. PROD pane excluded unless ticked (UI_SPEC §5). Input-locked or read-only pane never receives. `#F06FC6` BROADCAST plate on every receiving pane + title-row indicator. Paste into a group confirms once and shows the target count. IME pre-edit is never sent; only committed text. Run-on-N: plain Enter never executes, +1 tick per PROD host (UI_SPEC §11 step table) | TSF (Win) / IBus-Fcitx (Linux) commit semantics in CI where possible, else manual. Win/Linux key for "toggle broadcast" must not take a terminal Ctrl chord (APP-009) | **High** (wrong-target input R1/R4) | **M** (UI design + production safety + tier change) | Day 5 (after A's tree API) |
| **C Native SSH** | SSH-001/003/004/005/008/009/013 on `crates/ssh`; in-pane auth cards (DES-005 B4) | `crates/ssh/**`, `apps/desktop/src/connect.rs`, new `auth_card.rs` | Fixtures (`cargo xtask ssh-fixtures up`): shell + SFTP on one TCP connection with one auth (REG-008). Changed host key = hard stop before any credential (SSH-008). Cancel sends nothing (REG-028). Prompts never steal focus (REG-043). 3-hop ProxyJump. Agent auth | **Windows priority**: removes the "needs built-in engine" Files state. Pageant + `\\.\pipe\openssh-ssh-agent`. Linux: `SSH_AUTH_SOCK` + Flatpak `--socket=ssh-auth` | **High** | **M** (SSH, threat model) | Day 1 (continues) |
| **D Vault + password managers** | Wire VAULT-001/101 into the app (credential picker in the session editor, Credentials tool tab); VAULT-102 providers: `op`, `bw`, `keepassxc-cli` | `crates/vault/**` (new `providers/`), `apps/desktop/src/session_editor.rs` (picker only), new `credentials_view.rs` | VAULT-101 acc 1–4 (100-session rotate fixture, reference count on delete, keychain byte scan REG-032). Providers: stub CLIs on PATH in tests, structured args only, timeout → actionable error, secret never on disk or in logs (scan), missing CLI = clear state | Win Credential Manager and Linux Secret Service run **in CI** (headless gnome-keyring-daemon on a dbus session). No Secret Service = "can't save" state, never plaintext (PLATFORM_GAPS §3). Provider CLI names differ (`op.exe`) | Med-High | **M** (vault) | Day 3 |
| **E Tunnels** | TUN-001 manager: local/remote/dynamic, named groups, autostart (never a PROD carrier on restore), loopback default, port-conflict check | new `crates/tunnels/**` (model, state machine, `tunnels.toml`), new `apps/desktop/src/tunnels_view.rs` | TUN-001 acc 1–5 (IPv4/IPv6 via jump; non-loopback bind confirm + warning REG-034; port in use named before start; 1000 start/stop cycles leave no orphan sockets or processes REG-012; sleep/wake REG-018) | Interim carrier = OpenSSH `-N -L/-R/-D` with structured args on all 3 OSes. Swap to the `crates/ssh` carrier trait when WP-C lands. Windows job object kills children on exit | Med | **M** (SSH, threat model: listeners) | Day 3 |
| **F Serial + Telnet** | SER-001; PROTO-001; TERM-104 paste pacing; SER-001 hex view/send + per-line timestamps (amendment) | new `crates/serial/**`, new `crates/telnet/**`; `ByteBackend` impls; serial/telnet pages as new files under `apps/desktop/src/editor_pages/` | SER-001 acc 1–4 (socat pair in Linux CI: line settings read back, BREAK received, replug → reconnect offer, idle ~0 % CPU). Telnet: option negotiation fuzzed (REG-025), ^M mode, clear-text warning on PROD. Paste pacing per line and wait-for-echo | Windows COM naming; no virtual pair on hosted runners → manual (record it). macOS `/dev/cu.*`. Linux `dialout` group; Flatpak needs `--device=all`; `serialport` with `default-features=false` (no libudev) | Med | **L** (UI) + threat-model note for telnet | Day 3 |
| **G Connections manager depth** | SESS-002 inheritance + bulk edit + tag filter; SESS-007 CSV/JSON import + export/restore; APP-104 snapshots; SESS-001 10k benchmark; **SESS-112** health; **SESS-113** smart folders | `crates/sessions/src/{inherit,query,csv,backup}.rs` (new), `workspace/sidebar.rs`, `benchmarks/` (new sessions bench) | SESS-002 acc 1–5 (override never leaks REG-055; bulk edit of 10k sessions, longest main-thread task ≤ 50 ms). Hostile CSV fuzz corpus. Backup: N snapshots, restore round trip, damaged file left untouched. Health: no background polling, check only on demand | Path and line-ending handling for CSV from Windows Excel (UTF-16/BOM, CRLF). Data dir per OS via `data_dir()` | Low-Med | **L** (tree UI) | Day 3 |
| **H Files panel parity** | SFTP-003 binding + follow modes (OSC 7, TERM-011); SFTP-006 external-editor safe save; XFER-002 temp + rename + SHA-256; XFER-102 conflict policy; **SFTP-105** open terminal here | `crates/files/**`, `apps/desktop/src/files_panel.rs`; OSC 7 parser as a new `crates/terminal/src/osc7.rs` | SFTP-003 acc 1–4 (nested ssh banner, REG-026; rapid tab switch, REG-004). Remote changed while editing → conflict sheet, never a silent overwrite (REG-044). Transfer reports success only after verify (XFER-002). Overwrite/skip/rename/apply-to-all preview | Windows: real only after WP-C; until then keep the explicit state. Windows path rules (reserved names, `:`) on download | Med-High | **M** (SFTP/transfer) | Day 3 (OpenSSH path), Windows after C |
| **I Windows + Linux bring-up** | TERM-001 ConPTY; TERM-111 shell detection (WSL distros, pwsh 7/5, Git-Bash, MSYS2; `/etc/shells`); APP-102 AppImage/deb + MSI skeleton; launch smoke test | `.github/workflows/**`, `apps/desktop/src/platform.rs`, new `apps/desktop/src/shells.rs`, `xtask/**` (bundle targets) | CI matrix green on `ubuntu-24.04`, `windows-2025`, `macos-15`. Launch smoke test under Xvfb / Windows hosted runner opens a window and exits cleanly. Shell detection unit tests on fake `wsl -l` / registry output. ConPTY NuGet `conpty.dll` + `OpenConsole.exe` load beside the exe (PLATFORM_GAPS §5) | Private repo = billed CI minutes (owner gate). Full matrix nightly, Linux on every PR (PLATFORM_GAPS §6). Nothing here can be verified on the dev Mac | Med (verification only via CI) | none now (release-readiness gate later) | Day 1 |
| **J Network toolbox slice** | TOOL-001: ping, TCP port test, DNS lookup, WoL, subnet calc, as one tool tab | new `crates/nettools/**`, new `apps/desktop/src/toolbox.rs` | WoL packet bytes = 6×FF + 16×MAC. Subnet calc table tests (v4/v6). Port test against a local listener and a closed port. Ping: no parsing of localized `ping` text | Windows: `IcmpSendEcho`; macOS/Linux unprivileged ICMP datagram socket (Linux `ping_group_range` may forbid it → fall back to TCP probe and say so). WoL broadcast needs an explicit action | Low | **L** | Day 3 |
| **K Snippets (stretch)** | AUTO-001 slice: saved snippets with variables, send via paste guard to a pane or a broadcast group; no keystroke recording | new `crates/automation/**`, new `apps/desktop/src/snippets.rs` | Snippet with `${host}` expands per target. Secrets never stored (keychain refs only). Paste guard applies | Same as B | Low | **L** | Day 8, by B's agent |

### 4.2 Calendar and parallelism
| Days | Parallel work packages (max 6) | Merge gate |
|---|---|---|
| 1–2 | Lead: WP-0 · parallel: C (continue), I | build + tests + clippy + fmt after each merge |
| 3–7 | A, C, D, E, F, G, H, I, J (run at most 6 at once: A, C, D, G, H, I, then E, F, J as slots free up) | Design reviews: A (UI), C (SSH), D (vault), H (SFTP) |
| 5–10 | B (after A's `PaneTree` API is merged) | Design review B **before** merge (safety + tier change) |
| 8–10 | K (stretch), E/H switch to the `crates/ssh` carrier, Windows Files panel live | Release-readiness dry run: CI artifacts on 3 OSes |

## 5. Proposed features.toml additions and amendments (paste-ready; lead decides)

```toml
[[feature]]
id = "TERM-120"
name = "Tile view: show N tabs/sessions as an auto grid in one tab (2/4 presets like MobaXterm, up to 16), entry point for broadcast"
area = "terminal"
tier = "P0"
status = "planned"
test_status = "none"
mobaxterm = "both"
source = "MobaXterm docs §1.3 (2/4-terminal split, MultiExec view); Termius Split View up to 16 (termius.com/blog/broadcast-input); owner request 2026-11-27 'split view and multi input'"
notes = "Builds on TERM-004 PaneTree; each tile keeps its own identity strip; no reconnect when leaving tile view."

[[feature]]
id = "SESS-112"
name = "Connection health in the session tree: last connected, last result (ok / auth failed / host-key stop / unreachable), on-demand reachability check"
area = "sessions"
tier = "P1"
status = "planned"
test_status = "none"
mobaxterm = "both"
source = "MobaXterm ping from session menu (changelog 10.0, 24.1); owner request 'cool ssh/connections manager'"
notes = "No background polling (ENGINEERING_RULES §4 idle 0 %); check only on user action or on connect; metadata is local, never in shared/linked files."

[[feature]]
id = "SESS-113"
name = "Saved searches / smart folders (tag, environment, kind, text, health) in the sidebar and the box"
area = "sessions"
tier = "P1"
status = "planned"
test_status = "none"
mobaxterm = "none"
source = "iTerm2 taggable searchable profiles (iterm2.com/features.html); owner request 'how connections are organized'"

[[feature]]
id = "SESS-114"
name = "Pre/post-connect local tasks per session/folder (e.g. VPN up/down) with structured args and a visible step in the diagnostics timeline"
area = "sessions"
tier = "P2"
status = "planned"
test_status = "none"
mobaxterm = "none"
source = "Royal TS VPN open/close tasks (royalapps.com/ts/win/features); RDM integrated VPN management (devolutions.net/remote-desktop-manager/features/)"
notes = "Never shell-interpolated; never runs on restore for PROD; policy-lockable (POL-001)."

[[feature]]
id = "SSH-111"
name = "Key generation (Ed25519/ECDSA/RSA, passphrase into keychain, OpenSSH + PPK export) and deploy public key to a host (ssh-copy-id equivalent, append-only, fingerprint shown)"
area = "ssh"
tier = "P1"
status = "planned"
test_status = "none"
mobaxterm = "both"
source = "MobaKeyGen (MobaXterm docs §5.1); Termius keygen (termius.com)"
notes = "Use vetted crates only (no own crypto, ENGINEERING_RULES §5); deploy never rewrites authorized_keys, only appends after a verified host key."

[[feature]]
id = "SFTP-105"
name = "Open terminal here: from a Files folder, open a new pane on the bound host in that directory (or cd the bound pane via paste guard)"
area = "sftp"
tier = "P1"
status = "planned"
test_status = "none"
mobaxterm = "none"
source = "USER_PAIN_POINTS top requests #10 (Submarine #226, #72)"
notes = "Only on the Files panel's bound host+identity (REG-026); path quoted as data, never interpolated into a shell string unescaped."

[[feature]]
id = "TERM-118"
name = "Paste history (bounded, in memory, entries flagged secret by the paste guard excluded, cleared on lock/quit)"
area = "terminal"
tier = "P2"
status = "planned"
test_status = "none"
mobaxterm = "none"
source = "iTerm2 paste history (iterm2.com/features.html)"
notes = "Optional encrypted persistence only after a vault design review."

[[feature]]
id = "APP-110"
name = "App lock: lock the window after inactivity or on demand, unlock via OS authentication; sessions keep running, content hidden"
area = "app"
tier = "P2"
status = "planned"
test_status = "none"
mobaxterm = "none"
source = "WindTerm lock screen (github.com/kingToolbox/WindTerm)"
notes = "Shares the unlock path with VAULT-003; never stores an app password of its own."

[[feature]]
id = "AUTO-106"
name = "Runbooks: Markdown notes per session/folder with runnable snippet blocks (send via paste guard or Run-on-N, never auto-run)"
area = "automation"
tier = "P2"
status = "planned"
test_status = "none"
mobaxterm = "none"
source = "Warp notebooks (warp.dev/all-features)"

[[feature]]
id = "VAULT-103"
name = "Opt-in import of MobaXterm saved passwords with the user's master password, straight into the OS keychain"
area = "vault"
tier = "P2"
status = "planned"
test_status = "none"
mobaxterm = "both"
source = "USER_PAIN_POINTS top request #3 (migration); MobaXterm master-password store (docs §3.1); CVE-2025-0714 (zero-IV store)"
notes = "Needs the vault review gate; MobaXterm store format not verified; nothing decrypted is ever written to disk or logs."
```

**Tier changes and acceptance amendments (not new IDs)**
| ID | Change | Reason |
|---|---|---|
| AUTO-003 | P1 → **P0**. Add acceptance: scopes = panes in a tab / selected tabs / tile view (TERM-120); sync scrolling; PROD excluded unless ticked; read-only panes skipped; IME pre-edit never sent | Owner E4; MobaXterm headline (MX-F); WT 1.19, Termius, WindTerm all have it |
| AUTO-002 | P1 → **P0** (minimal: preview, canary, per-host status) | UI_SPEC §3 rule 9: live broadcast never ships before Run-on-N |
| VAULT-102 | P1 → **P0** (1Password, Bitwarden, KeePassXC CLIs) | Owner E3 "password managers"; MobaXterm has none |
| PROTO-005 | P2 → **P1**, tied to SSH-018 | Top request #6; no embedded X server (won't do) |
| MON-001 | P2 → **P1** minimal bar (opt-in) | MobaXterm turns it on by default since 25.2 (M#179) |
| PROTO-008 | P2 → `deferred` / won't do | Attack surface; SOCKS tunnel + system browser instead |
| TERM-004 | Add acceptance: zoom pane, swap, move pane to tab, duplicate pane, dim inactive panes, 2/4 presets | WT panes doc; iTerm2; MobaXterm §1.3 |
| SER-001 | Add acceptance: hex view/send, per-line timestamps, auto-reopen on replug | CA#31 (Tabby, WindTerm) |
| SSH-012 | Add acceptance: one-key reconnect of the focused pane and "reconnect all disconnected in this window" (PROD needs an explicit action) | sshyard #98 (USER_PAIN_POINTS #11) |
| TOOL-001 | Add whois (P2 slice) | Task brief; MobaXterm whois not verified |

## 6. Could not verify
- Anything on Windows or Linux: no MyTerm build has run on either (ENGINEERING_RULES §10: "not verified").
- MobaXterm **whois** support; complete Tools menu list (the manual has no full list, MX-D).
- iTerm2 broadcast input and Xshell "send to all sessions": known features, but not on the fetched pages. Warp synchronized-inputs page returned 404.
- Termius Split View limit of 16 and the broadcast-in-split-view rule: from search-result summaries of `termius.com/blog/broadcast-input`. The page itself was not fetched.
- Reddit / G2 complaint threads: not reachable by automated fetch (same limit as COMPETITIVE_ANALYSIS). §3 relies on GitHub trackers listed in USER_PAIN_POINTS.
- MobaXterm saved-password store format (VAULT-103) and whether import is feasible.
- Hosted-runner support for a serial virtual pair or Secret Service on Windows/macOS: assumed manual or CI-dependent.
