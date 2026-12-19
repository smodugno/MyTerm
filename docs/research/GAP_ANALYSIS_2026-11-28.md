# Gap analysis 2: what users of comparable tools rely on that MyTerm still lacks

- **Date:** 2026-11-28. Competitor-research pass. Desk research only: no build, no run, and no file edited except this one.
- **Inputs:** `docs/ENGINEERING_RULES.md`, `ROADMAP.md`, `docs/features.toml` (190 rows: **142 planned, 47 partial, 1 in_progress, 0 implemented/verified**), `docs/research/GAP_ANALYSIS_2026-11-27.md` (**GA1**), the maintainer's task list, and a file listing of `apps/desktop/src` and `crates/`.
- **Scope:** GA1 mapped MobaXterm parity row by row. This pass does three things. It refreshes competitors against their 2025–2026 pages. It adds tools GA1 did not cover: mRemoteNG, Electerm, Ásbrú, Remmina and NETworkManager. It then ranks the remaining holes in **daily use**.
- **Not a decision.** New IDs and tier changes are proposals. The lead decides them and records them in the maintainer's decision log.
- **"Tectonic":** no terminal or SSH product by that name turned up in a web search (2026-11-28), so it is left out.

## 0. Where MyTerm stands (since GA1, one day ago)
GA1's "P0 now" packages have mostly **started**. The following rows are now `partial`:
- TERM-004: splits, up to 9 panes in columns, rows or a grid.
- AUTO-003: per-tab multi-input, with the PROD second toggle.
- TUN-001: engine plus `tunnels_view.rs`.
- SER-001: serial with vendor presets.
- PROTO-001: Telnet.
- TOOL-001: ping, traceroute, port check, A/AAAA lookup and WoL.
- VAULT-101 and VAULT-102.
- SESS-111: RDP/VNC opened in the system client.
- SFTP-105.
- XFER-002 and XFER-102.
- SSH-001 to SSH-013: built-in engine tabs with in-pane sign-in.

The command bar and menus have also landed (DES-006).

What is still `planned` is mostly the **daily-use layer** that every competitor has:
- logging (TERM-014)
- reconnect (SSH-012)
- snippets or quick commands (AUTO-001)
- Run-on-N (AUTO-002)
- keyword highlighting (TERM-015)
- workspaces and restore (WS-001)
- settings UI (APP-007)
- startup command (SSH-101)
- URL and IP click (TERM-107)
- bulk edit and inheritance (SESS-002 hole)
- CSV import and backups (SESS-007, APP-104)

**Ordering warning (production safety):** AUTO-003 broadcast is now `partial`, but AUTO-002 Run-on-N is still `planned`. UI_SPEC §3 rule 9, cited in GA1 §5, says live broadcast never *ships* before Run-on-N. It is fine in dev builds, but AUTO-002 must land before any public release.

**Possible status drift (lead to verify):**
- `apps/desktop/src/palette.rs` already has a fuzzy command list, but APP-004 is `planned`.
- `apps/desktop/src/tunnels_view.rs` exists, but the TUN-001 notes say "engine only".

## 1. Sources
| Code | URL (fetched 2026-11-28 unless noted) |
|---|---|
| MX-CL | https://mobaxterm.mobatek.net/download-home-edition.html: changelog 25.0 (2025-01-18) → **26.6 (2026-10-25)** |
| MX-F | https://mobaxterm.mobatek.net/features.html |
| SCRT | https://www.vandyke.com/products/securecrt/features.html · 9.7 release (2025-12-09): https://vandyke.com/aboutus/news/pressreleases/securecrt/securecrt97.html · beta history: https://www.vandyke.com/products/beta/securecrt/history.txt (search summary) |
| RTS | https://royalapps.com/ts/win/features (the TSX page failed to fetch) |
| RDM | https://devolutions.net/remote-desktop-manager/features/ · tools: https://docs.devolutions.net/rdm/user-interface/content-area/dashboards/macros-scripts-tools · https://docs.devolutions.net/rdm/ribbon-menu-bar/tools/network-scan (search summary) |
| MRNG | https://github.com/mRemoteNG/mRemoteNG (stable 1.76.20) · https://mremoteng.readthedocs.io/en/latest/ · https://mremoteng.readthedocs.io/en/latest/user_interface/external_tools.html |
| TRM | https://termius.com/ · https://docs.termius.com/terminal/snippets · https://docs.termius.com/llms.txt (docs index) |
| TBY | https://github.com/Eugeny/tabby |
| WIND | https://github.com/kingToolbox/WindTerm (2.7.0 prerelease 3, 2025-02-10) |
| XSH | https://www.netsarang.com/en/xshell/ · Xshell 8 items (log viewer, auth profiles, tab groups, quick start) come from search summaries of netsarang.com and its Atlassian wiki. **Not fully verified** |
| ELT | https://electerm.org/ · https://github.com/electerm/electerm |
| ASB | https://github.com/asbru-cm/asbru-cm |
| RMN | https://remmina.org/ |
| IT2 | https://iterm2.com/features.html · https://iterm2.com/news.html (3.7, 2026-09-08) |
| WT | 1.24 preview: https://devblogs.microsoft.com/commandline/windows-terminal-preview-1-24-release/ · 1.25 preview (2026-03-05): https://devblogs.microsoft.com/commandline/windows-terminal-preview-1-25-release/ (both via search summaries) · broadcast 1.19 and panes: as in GA1 |
| WARP | https://www.warp.dev/all-features |
| NWM | https://github.com/BornToBeRoot/NETworkManager |

## 2. Competitors: only what matters to MyTerm users
| Tool | Relevant features (2025–2026) | Src |
|---|---|---|
| **MobaXterm 25.x–26.6** | 26.6: IME composition, multi-line PAM prompt and URL detection in SSH/SFTP prompts, SSH browser follows the path even when hidden. 26.4: smart card (CAPI), "open SFTP session with same parameters", SSH-browser location, overwrite confirmation. 26.2–26.3: malicious-paste warning that can be **edited before sending**, paste checked once for multi-terminal paste, **duplicate tunnel**. 26.1: open-session dots and jump to tab, per-session icons. 26.0: `livesession` / `createsession` from scripts, **import RDM + generic CSV**, quick-connect completion and "Help", drag to reorder tunnels. 25.4: Windows SSH agent, **macros that include macros**, **millisecond timestamps in logs**, Windows Hello. 25.3: find in files. 25.2: ML-KEM, remote monitoring on by default, RDP reconnect also reconnects its SSH tunnel. 25.1: SSH proxy via netcat/socat | MX-CL |
| **SecureCRT 9.7** | **Snapshots** (session groups + layout). **Active Sessions Manager** with multi-select disconnect/close/lock and "Connect SFTP Session". **Command window**: send to active / all / tab group / visible sessions. **Button bar** (commands, scripts, external programs, per session). **Command Manager** (foldered). Regex keyword highlighting plus **ad hoc highlighting**. Credential sets, including **username-less entries for enable passwords** and "always prompt". Multi-session edit. Logging with filename substitutions, daily rotation and log-on-connect. Script recorder, Python. **Built-in TFTP server**. Serial **hex view**. Raw mode. Tab groups and tiling. SFTP tab from an SSH session | SCRT |
| **Royal TS** | Credential objects with **folder inheritance**. **Dynamic credentials** (fetched at open). **Key Sequence Tasks** to one or many sessions. **Command Tasks** (VPN, built-in ping and traceroute). Templates. **Bulk add / bulk edit**. Dynamic folders. Secure Gateway. KeePass/LastPass credentials. Dashboards | RTS |
| **Devolutions RDM** | Integrated VPN management. Credential injection. Macros / scripts / tools dashboard run against the selected entry. **Ping, continuous ping, port scan, "check if host is online"**. Network scan. Quick connect. Audits | RDM |
| **mRemoteNG 1.76** | Connection tree with **folder inheritance**. **External Tools** that pass `%HOSTNAME%`, `%PORT%`, `%USERNAME%` etc. of the selected connection to any program (also `%PASSWORD%`, a leak pattern). Port scan. Credential vault connector. Import/export. Quick connect | MRNG |
| **Termius** | **Snippets**: run on selected hosts or "Run in all tabs", saved targets, **startup snippet per host**, packages. Workspaces with **broadcast** and templates. **Session logs**. Port forwarding. Serial, Telnet, Mosh. FIDO2, key generation. Groups and tags. Autocomplete (rejected, UI_SPEC §16). Cloud and team vaults (rejected, §3) | TRM |
| **Tabby** | Serial with hex I/O and auto-reconnect. **Login scripts**. Jump hosts. Zmodem. Encrypted vault. quick-cmds plugin (send to one or all tabs) | TBY |
| **WindTerm** | Sync input. Session and layout restore. Lock screen. Auto-login (password/key/kbd-int/GSSAPI). Focus mode. Free type mode | WIND |
| **Xshell 8** | Quick commands. **Triggers**. **Compose pane**. Script recording. Authentication profiles. Highlight rules. Coloured **log viewer**. Tab groups. RDP in tabs | XSH |
| **Electerm** | Quick commands **+ triggers**. Input to one or all terminals. **Tunnels start/stop from the session toolbar**. Jump hosts, per-session proxy. Zmodem + trzsz. Global hotkey drop-down. **Workspace restore**. Sync via gist/WebDAV (N: no cloud; SESS-003 instead). AI agent (N by default, AI-001) | ELT |
| **Ásbrú CM** | **Pre/post-connection local commands**. Macros (local or sent). **Expect automation** (chain logins, auto-answer prompts, **line-send delays**). KeePassXC. Cluster connections. WoL. Local/global variables. Tray | ASB |
| **Remmina** | RDP, VNC, SPICE, SSH, X2Go as plugins. Kiosk. Multi-monitor. SSH tunnel per RDP/VNC profile: known feature, **not on the fetched page** | RMN |
| **iTerm2 3.7** | Triggers. Password manager (keychain, typed only at prompts). **Paste history**. Instant replay. Captured output. Badges. **Tagged profiles + automatic profile switching by host**. **Per-line timestamps**. Annotations. **Search across all tabs**. **Advanced paste** (edit before paste). Tab groups (3.7) | IT2 |
| **Windows Terminal 1.24/1.25** | Kitty keyboard, new windowing model, Extensions page and SSH profiles (1.24). **Settings search** (1.25). Broadcast input to panes (1.19, GA1) | WT |
| **Warp** (terminal side) | Blocks. Parameterised workflows. Notebooks/runbooks. Launch configurations. **History search with exit codes** | WARP |
| **NETworkManager** (notable, Windows) | **Ping monitor** (many hosts). IP/port scanner. Traceroute. DNS lookup. **LLDP/CDP capture**. PuTTY/RDP/PowerShell tabs | NWM |

## 3. Gap list
Criterion: present in ≥2 competitors, or a MobaXterm signature feature, and in MyTerm missing, `planned`, or `partial` with a real hole.

**Size:** S ≤ 3 agent-days · M ≤ 2 weeks · L more than 2 weeks.

**Safety:** UI_SPEC §5 concern. "Wrong host" means a risk of acting on the wrong host.

### 3.1 Terminal ergonomics and logging
| # | Gap | Who has it | User value | features.toml | Size | Deps | Safety |
|---|---|---|---|---|---|---|---|
| G1 | Session logging: auto-start on connect, filename templates, rotation, ms timestamps | MX (25.4 ms), SCRT, TRM, XSH, ASB | Change records and audit evidence. Network engineers need it for every change window | TERM-014 planned P0 | M | APP-007 for paths. Hot path: write off the UI thread with a bounded queue | Log names carry session/host. Never log SecureInput (prompt answers are not echoed anyway). Fail loudly when the disk is full |
| G2 | Keyword highlighting (vendor rule sets) + ad hoc "highlight this word" | MX, SCRT (9.7 ad hoc), XSH, IT2 triggers | Spot `%ERR`, `down`, IPs and interface names in long output | TERM-015 planned P0 (ad hoc = amendment) | M | Rule matching on visible rows only; zero-alloc test (§4) | None (display only) |
| G3 | Ctrl/Cmd+click URLs, paths, IPs; keyboard hints | MX, IT2, WT, TBY | Fewer copy/paste errors | TERM-107 planned P0, TERM-117 planned P0 | S | TERM-008 scheme confirmation | Click on an IP must not auto-connect; open the quick-connect card prefilled |
| G4 | Paste pacing / line-send delay, wait-for-echo | MX, SCRT, ASB ("line-send delays") | Pasting configs into serial/telnet gear without dropped lines | TERM-104 planned P0 | S | Serial/telnet backends exist (partial) | Pacing keeps the paste guard. Cancel stops mid-paste and shows the line count sent |
| G5 | Edit the paste inside the paste-guard card | MX 26.2, IT2 advanced paste | Fix one line instead of cancelling | TERM-009 / SAFE-101 partial (amendment) | S | — | Re-run the analysis on the edited text |
| G6 | Per-line timestamps in view (toggle) | IT2, MX logs, SER-001 amendment in GA1 | Correlate output with incidents | NEW slice of TERM-014 / SER-001 | S | Line metadata in the grid (perf check) | — |
| G7 | Search across all tabs | IT2 | "Which device printed this?" | TERM-006 partial (one pane only) + SRCH-001 P1 | M | TERM-005 | Results show the host strip for each hit |
| G8 | Global drop-down hotkey terminal | ELT, IT2, WT, MX popup console | Quick local shell | TERM-101 planned P1 | M | Wayland portal | — |
| G9 | Paste history | IT2 | Re-send a recent command | TERM-118 planned P2 | S | — | Exclude secrets; memory only |

### 3.2 Connections and session management
| # | Gap | Who has it | User value | features.toml | Size | Deps | Safety |
|---|---|---|---|---|---|---|---|
| G10 | **Reconnect bar + one-key reconnect** (+ "reconnect all dropped") | MX, SCRT, TRM, WIND, TBY auto-reconnect | The most frequent action after a VPN blip | SSH-012 planned P0 | S–M | SSH-001 engine (partial) | Same host + identity only; host key re-verified; PROD needs an explicit press; never auto-reconnect into a mid-paste |
| G11 | **Workspaces / snapshots / restore last session** | SCRT 9.7 snapshots, WARP launch configs, WIND, ELT, TRM templates, MX | Morning start in one click | WS-001 planned P0 | M | TERM-004 tree save; TUN-001 | Restore = cold tabs; PROD never auto-connects (WS-001 acc) |
| G12 | Startup command after connect | MX, TRM startup snippet, TBY login scripts | `sudo -i`, `terminal length 0`, `cd /var/log` | SSH-101 planned P0 (field exists in `Entry.ssh.remote_command`) | S | — | Show the command in the connect phase (DES-005 M9). Never contains secrets |
| G13 | **Login scripts / expect (wait-for → send)** for telnet/serial/SSH | ASB expect, TBY login scripts, SCRT scripts, MX macros, IT2 triggers | Automate console-server menus and `enable` on gear without an exec channel | **NEW AUTO-107** (AUTO-001 covers no prompt-driven steps; SSH-101 covers exec only) | M | AUTO-001 model; TERM-104; VAULT-101 | Secrets only as vault refs, released into a prompt the bound host shows; stop on an unexpected prompt; each step visible; PROD: preview before the first run |
| G14 | Bulk edit + folder inheritance | RTS, MRNG, SCRT multi-session edit, MX "copy settings to group" | Rotate a jump host or username on 500 devices | SESS-002 partial (hole) | M | Store query API | Inheritance never leaks overrides (REG-055). Diff preview for PROD sessions |
| G15 | CSV/JSON import + native backup; automatic config snapshots | MX 26.0 (CSV + RDM), RTS bulk add, MRNG import/export | Bring a CMDB export; undo a bad edit | SESS-007 planned P0, APP-104 planned P0, SESS-107 P1 (RDM, mRemoteNG) | S–M | — | Hostile-CSV fuzz; dry run first |
| G16 | Connection health / "is online" / continuous ping | RDM, RTS ping tasks, MX ping, NWM ping monitor | See which devices are down before connecting | SESS-112 planned P1, TOOL-001 partial | S | TOOL-001 probe | On demand only (idle 0 %); never in shared files |
| G17 | **External tools on the selected session** (`${host}`, `${port}`, `${user}` → any program) | MRNG, RDM tools, RTS command tasks, SCRT button bar | Open Wireshark, a browser, Ansible or Winbox for this device | **NEW SESS-115** | S | SESS-109 variables | Structured argv only; **no secret variable** (MRNG `%PASSWORD%` is the anti-pattern); confirm on first run; shows which session it runs for |
| G18 | Pre/post-connect local tasks (VPN up/down) | RTS, RDM VPN, ASB | Connect through a corporate VPN without leaving the app | SESS-114 planned P2 | M | G17 runner | Never on restore for PROD; policy-lockable |
| G19 | Active-sessions list with bulk actions (disconnect, close, lock, reconnect) | SCRT 9.7 ASM, MX dots | Manage 40 open devices | TERM-003 partial "Open view" (amendment: bulk ops) | S | SAFE-002 lock | Bulk close confirms the count and the PROD members |
| G20 | Tab groups | SCRT, XSH, IT2 3.7 | Keep the site-A and site-B work apart | TERM-003 (P1 part) | M | — | — |

### 3.3 Automation
| # | Gap | Who has it | User value | features.toml | Size | Deps | Safety |
|---|---|---|---|---|---|---|---|
| G21 | **Snippets / quick commands / button bar** | MX macros, SCRT button bar + Command Manager, XSH, TRM, ELT, TBY plugin, ASB, RDM | One click for `show run`, `df -h`, etc. Owner: "macros" | AUTO-001 planned **P1** (GA1 proposed a P0 slice) | M | Router sink from AUTO-003; paste guard | Target pane and host shown on send; paste guard applies; no secrets stored |
| G22 | **Run-on-N** with per-host results | TRM "run on hosts", RTS key-sequence to many, SCRT send-to-all, MX MultiExec | Safe fleet change; **must precede a broadcast release** | AUTO-002 planned P0 | M–L | G21 | Preview, canary and per-host exit status; PROD tick (UI_SPEC §11) |
| G23 | Compose / command window (send to active / all / group / visible) | SCRT command window, XSH compose pane, ELT quick input | Draft a multi-line change and then send it | AUTO-102 planned P1 | S–M | AUTO-003 scopes | Shows target count and PROD members; paste guard |
| G24 | Output triggers (highlight / notify; send opt-in) | IT2, XSH, ELT, ASB expect | "Tell me when the reload finishes" | AUTO-101 planned P1 | M | G2 matcher | Send action off for PROD; never sends credentials |
| G25 | Script recording | SCRT, XSH, MX macros | Turn a manual procedure into a snippet | AUTO-001 (recorder part) | M | G21 | Never records SecureInput |

### 3.4 Files, transfer, tunnels, protocols, tools
| # | Gap | Who has it | User value | features.toml | Size | Deps | Safety |
|---|---|---|---|---|---|---|---|
| G26 | SFTP-only tab "with the same parameters" / dual pane | MX 26.4, SCRT ASM + SecureFX, XSH/Xftp | Big transfers without a shell pane | SFTP-005 planned P1 (amendment: open from a session) | M | SFTP over the built-in engine (NEXT_ACTIONS #5) | Bound identity strip on the tab |
| G27 | ZMODEM / trzsz | MX, SCRT, XSH, TBY, ELT | Files through console servers and serial | XFER-101 planned P1 | M | Byte backends | Off by default for PROD; size caps; save dir asked |
| G28 | Tunnels tied to a session, start/stop from the tab, duplicate, reorder | ELT, MX (26.0 reorder, 26.2 duplicate), SCRT | No second app for port forwards | TUN-001 partial (hole: session link, built-in carrier) | S–M | SSH engine carrier | Loopback default; non-loopback bind warning (REG-034) |
| G29 | Built-in **TFTP server** (firmware/config push) | SCRT, MX | Classic network-engineer task | SRV-001 planned P2 (proposal: **P1 TFTP slice**) | M | — | Off by default; explicit interface; read-only root unless write ticked; auto-stop. **Port 69 needs admin rights: owner action, or use a high port** |
| G30 | Telnet/RDP/VNC through a jump host | MX SSH gateway, RTS Secure Gateway, RMN SSH tunnel | Lab gear behind a bastion | TUN-101 planned P1 | M | TUN-001 | Identity strip shows the hop chain |
| G31 | Key generation + deploy | MX MobaKeyGen, TRM | Onboard a new host | SSH-111 planned P1 | S–M | vetted crates | Append-only deploy after a verified host key |
| G32 | Embedded RDP | MX (64-bit engine 26.6), XSH, RTS, RDM, MRNG, RMN, ELT | Mixed Windows shops | PROTO-003 planned P1 (system client works today, SESS-111) | L | — | — |
| G33 | Continuous multi-host ping monitor; subnet calc; PTR/dig | NWM, RDM, MX tools | Watch a maintenance window | TOOL-001 partial (hole) | S | — | Rate limits |
| G34 | Username-less "enable/secret" credential released at a device prompt | SCRT 9.7 | Cisco `enable` without retyping | VAULT-101 partial (amendment) | S | G13 or auth card | Released only to the bound host and only at a detected prompt; never into the scrollback |

### 3.5 App shell
| # | Gap | Who has it | User value | features.toml | Size | Deps | Safety |
|---|---|---|---|---|---|---|---|
| G35 | **Settings UI with search** | All (WT 1.25 settings search, MX reorganised settings 25.3) | Most planned features need a place for options | APP-007 planned P0 (`app_settings.rs` has 3 keys only) | M | — | Policy-lock markers (POL-001) |
| G36 | App / session lock | SCRT ASM lock, WIND lock screen | Walk away from a NOC desk | APP-110 P2, SAFE-002 planned P0 | S–M | VAULT-003 | Content hidden; sessions keep running |

**Rejected again (no change from GA1):** IDE autocomplete and input editor (UI_SPEC §16). Cloud sync and team vaults (ENGINEERING_RULES §3; use SESS-003 with the user's own git or folder). Multiplayer and session sharing (needs a relay). Embedded browser (PROTO-008). AI on by default.

## 4. Ranked "build next": top 15
Ranking rules:
- Small or medium size first.
- Daily use felt by every user.
- Items the owner asked for explicitly: MobaXterm structure, split, multi-input, menus, password managers, all protocols.
- Fits files and crates that already exist.

**Owner** marks an item that needs an owner action.

| Rank | ID | Name | Size | Why now | Owner action |
|---|---|---|---|---|---|
| 1 | SSH-012 | Reconnect bar + one-key reconnect (+ reconnect all dropped) | S–M | Every competitor has it; it is the most common action after sleep or VPN; the built-in engine already reports `closed()` with a reason | — |
| 2 | TERM-014 | Session logging (auto on connect, templates, rotation, ms timestamps) | M | Audit and change evidence; MobaXterm, SecureCRT, Xshell and Termius all have it; P0 | — |
| 3 | AUTO-001 (P0 slice) | Snippets / quick commands rail with variables, send to pane or multi-input group | M | Owner wants MobaXterm macros; it appears in 8 competitors; it reuses the AUTO-003 router | — |
| 4 | AUTO-002 | Run-on-N: preview, canary, per-host exit status | M–L | **Release blocker for the AUTO-003 broadcast** (UI_SPEC §3 rule 9); owner "multi input" | — |
| 5 | SSH-101 | Startup command / exec mode (field already in `sessions::Entry`) | S | Cheap; Termius, Tabby and MobaXterm users expect it; the data model exists | — |
| 6 | WS-001 | Workspaces / snapshots / restore last layout (cold tabs) | M | SecureCRT 9.7 headline; every 10–100-tab user needs it | — |
| 7 | TERM-015 | Keyword highlighting with vendor rule sets + ad hoc highlight | M | MobaXterm signature (MX-F); network-engineer persona | — |
| 8 | TERM-104 | Paste pacing + wait-for-echo | S | Serial and telnet just landed; without pacing, config pastes drop lines on real gear | Owner: verify on a real serial device |
| 9 | SESS-002 hole | Bulk edit + folder inheritance | M | Royal TS, mRemoteNG and SecureCRT have it; owner "cool connections manager" | — |
| 10 | APP-007 | Settings tab with search (start with logging, keepalive, paste, highlight, theme) | M | Ranks 2, 7 and 8 need a home; WT 1.25 shows search is expected | — |
| 11 | SESS-007 + APP-104 | CSV/JSON import, export/restore, automatic snapshots | S–M | MobaXterm 26.0 added CSV + RDM import; data-integrity priority #1 | — |
| 12 | AUTO-102 | Compose / command window: send to active / all / tab / visible | S–M | SecureCRT and Xshell signature; safe partner to multi-input (shows targets first) | — |
| 13 | TERM-107 (+TERM-117 hints) | Click or keyboard-pick URLs, paths and IPs | S | Daily friction; IP click opens prefilled quick connect, never auto-connects | — |
| 14 | SESS-112 (+TOOL-001 ping monitor) | Health column: last result, on-demand "is online", continuous ping | S | RDM, Royal TS, MobaXterm and NETworkManager have it; owner "connections manager" | — |
| 15 | **NEW SESS-115** | External tools on the selected session (structured argv, `${host}`/`${port}`/`${user}`, no secrets) | S | mRemoteNG, RDM, Royal TS and SecureCRT have it; replaces dozens of niche integrations cheaply | — |

**Next after the top 15** (in order):
- NEW AUTO-107 login scripts / expect (M). Owner action: real gear to verify.
- TUN-001 session-linked tunnels.
- SFTP-005 SFTP-only tab.
- XFER-101 ZMODEM.
- SRV-001 TFTP slice. Owner: port 69 needs admin.
- TERM-003 active-sessions bulk ops.
- VAULT-101 enable-secret credential.
- AUTO-101 triggers.
- TUN-101 gateway for RDP/VNC/telnet.
- SSH-111 keygen.

**Owner actions that touch this list:**
- Windows/Linux verification of everything above needs billed CI minutes on the private repo, or a Windows VM (maintainer decision log).
- VAULT-102 real verification needs installed `op`/`bw`/`keepassxc-cli` and the user's own accounts.
- Serial, telnet and login-script behaviour on real network gear needs the home lab (memory: VMs not key-ready yet).
- No item in the top 15 costs money.

## 5. Proposed additions and amendments (paste-ready; lead decides)
```toml
[[feature]]
id = "SESS-115"
name = "External tools: run a user-defined local program for the selected session with ${host}/${port}/${user}/${session} variables (structured argv, no secret variables)"
area = "sessions"
tier = "P1"
status = "planned"
test_status = "none"
mobaxterm = "none"
source = "mRemoteNG External Tools (mremoteng.readthedocs.io/en/latest/user_interface/external_tools.html); RDM macros/scripts/tools; Royal TS Command Tasks; SecureCRT button bar external programs"
notes = "Never shell-interpolated; no password/secret variable (mRemoteNG %PASSWORD% is the anti-pattern); first run of each tool confirmed; the card names the session and host; policy-lockable (POL-001)."

[[feature]]
id = "AUTO-107"
name = "Login scripts: per-session wait-for-prompt → send steps (telnet, serial, SSH), with vault references for secrets and a visible step list"
area = "automation"
tier = "P1"
status = "planned"
test_status = "none"
mobaxterm = "both"
source = "Ásbrú expect automation (github.com/asbru-cm/asbru-cm); Tabby login scripts (github.com/Eugeny/tabby); SecureCRT scripts; MobaXterm macros"
notes = "Secrets only as VAULT-101 refs released into a prompt on the bound host; abort on an unexpected prompt or timeout; never recorded from SecureInput; PROD shows the steps before the first run."
```

**Amendments (no new IDs):**
| ID | Change | Source |
|---|---|---|
| AUTO-001 | P1 → **P0 slice**: snippet rail + variables + send to pane / multi-input group (no recorder yet) | Owner "macros"; 8 competitors (§3 G21) |
| AUTO-002 | Mark as a **release blocker for AUTO-003** | UI_SPEC §3 rule 9 |
| TERM-015 | Add ad hoc "highlight selection/word" until cleared | SecureCRT 9.7 (SCRT) |
| TERM-009 / SAFE-101 | Paste card text editable; re-analyse after edit; check a multi-pane paste once | MobaXterm 26.2–26.3 |
| TERM-014 | Millisecond timestamps; log-on-connect default per folder; optional in-view timestamps (G6) | MobaXterm 25.4; iTerm2 |
| TERM-003 | Open view gets multi-select bulk disconnect / close / reconnect / lock | SecureCRT 9.7 ASM |
| TUN-001 | Tunnels attached to a session (start/stop from the tab); duplicate; reorder | Electerm; MobaXterm 26.0/26.2 |
| SFTP-005 | "Open SFTP tab with the same parameters" from a session or open tab | MobaXterm 26.4; SecureCRT ASM |
| VAULT-101 | Username-less secret (enable password), released at a detected prompt on the bound host | SecureCRT 9.7 |
| TOOL-001 | Continuous multi-host ping monitor; subnet calc; PTR | NETworkManager; RDM |
| SRV-001 | Split out a P1 TFTP slice (read-only default, explicit interface, auto-stop) | SecureCRT, MobaXterm |

## 6. Could not verify
- The Royal TSX (macOS) page failed to fetch, so the Windows Royal TS page stands in for it.
- RDM ping and port-scan tools come from docs search summaries.
- The Windows Terminal 1.24/1.25 items come from search summaries; the official release notes URL returned 404.
- Xshell 8 items beyond the product page are from search summaries.
- Remmina SSH tunnels are not on its home page.
- iTerm2 broadcast input and tmux are not on the features page (same as GA1).
- No "Tectonic" product was found.
- Nothing in this file was run on Windows or Linux. Every platform claim about MyTerm is "not verified" (ENGINEERING_RULES §10).
