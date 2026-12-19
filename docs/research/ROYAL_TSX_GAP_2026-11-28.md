# Royal TSX (macOS) gap analysis

- **Date:** 2026-11-28. Desk research; nothing built or run.
- **Sources (fetched 2026-11-28):** https://www.royalapps.com/ts/mac/features (overview) and https://www.royalapps.com/ts/mac/features-all
  (the full list it links to). GA2 (`GAP_ANALYSIS_2026-11-28.md`) could only fetch the Windows page; this pass covers the macOS product itself.
- **Compared against:** `ROADMAP.md`, `docs/features.toml` (190 rows before this pass), `docs/research/GAP_ANALYSIS_2026-11-28.md` (GA2),
  `docs/REQUIREMENTS.md`, `docs/design/UI_SPEC.md` §7, `docs/ENGINEERING_RULES.md` §3/§5.
- **Method:** every distinct feature on both pages was listed and de-duplicated (Royal's per-protocol sub-features are folded into one row
  per protocol where our row already covers them). Each one got a status: **shipped** (our row is `partial`, the piece exists today),
  **roadmap** (a `planned` row, or a `partial` row whose missing part is this feature), **new** (no row; added in this pass) or
  **won't** (conflicts with our principles; see the last section). Royal's feature text is paraphrased.
- **Statuses are from `features.toml`, not from running the app.** Nothing here is verified on Windows or Linux (ENGINEERING_RULES §10).

## Feature table
| Royal TSX feature | Our status | Our id / new id | Prio | Notes |
|---|---|---|---|---|
| **Connection types** | | | | |
| SSH and Telnet terminals | shipped (partial) | SSH-001…013, PROTO-001 | P0 | Built-in engine and system OpenSSH tabs; Telnet crate |
| Serial port terminal | shipped (partial) | SER-001 | P0 | |
| RDP (FreeRDP, NLA, RD Gateway, proxies, redirection, smart sizing, multi-monitor, key remap) | shipped via system client; embedded on roadmap | SESS-111, PROTO-003 | P0 / P1 | System client handles gateway, NLA and redirection today; embedded RDP P1 |
| VNC and Apple Remote Desktop (clipboard, scaling, ARD auth) | shipped via system client; embedded on roadmap | SESS-111, PROTO-004 | P0 / P2 | macOS Screen Sharing already speaks ARD auth |
| Web connections (WebKit, nav bar, download manager, cookies, user agent) | roadmap (ADR-gated) | PROTO-008 | P2 | Only if the security-boundary ADR approves it |
| Web form auto-fill with stored credentials | won't | — | — | See below |
| FTP, FTPS (implicit/explicit), SFTP, SCP | shipped (partial) / roadmap | SFTP-001, PROTO-006, SFTP-002 | P0 / P2 | FTP core landed (PROTO-006 partial) |
| Dual-pane file browser | shipped (partial) | SFTP-005 | P1 | Commander tab, slice 1 |
| Live editing with automatic upload | roadmap | SFTP-006 | P0 | With remote-change detection; Royal's page does not describe a conflict check |
| Quick Look preview, permissions, hidden files, initial path | shipped (partial) / roadmap | SFTP-004 | P0 | |
| Overwrite / skip all, restore timestamps, large buffers | shipped (partial) | XFER-102, XFER-002, SFTP-001 | P0 | |
| FTP passive mode, certificate validation, proxy for transfers | roadmap | PROTO-006, SSH-010 | P2 / P0 | |
| Bonjour discovery of computers and FTP/SFTP hosts, Bonjour bulk add | **new** | **TOOL-104** | P2 | mDNS/DNS-SD browse on demand; cross-platform, not Bonjour-only |
| TeamViewer connections | won't | — | — | Proprietary, account-bound; launch it through SESS-115 if wanted |
| VMware / Hyper-V instance lists and power actions | partly covered | SESS-110, SER-101, PLUG-001 | P2 | Inventory via dynamic folders; VM consoles via SER-101; power actions only as a plugin |
| Windows Events, Services, Processes, Terminal Services, PowerShell views (need Royal Server) | won't (natively) | MON-001, SESS-101 | — | Needs a server component; PowerShell over SSH works in an SSH tab; `Enter-PSSession` fits a SESS-101 local command session |
| Performance view, External Apps (Windows edition only) | **new** (external apps) | **SESS-115** | P1 | Proposed in GA2 §5, now added |
| **Credentials** | | | | |
| Credential objects reused by many connections and folders, with inheritance | shipped (partial) | VAULT-101, SESS-002 | P0 | Folder inheritance is the open SESS-002 hole |
| Credentials pulled from 1Password, KeePass, LastPass; assign directly; reload | shipped (partial) | VAULT-102 | P0 | 1Password, Bitwarden, KeePassXC CLIs. LastPass not planned (see notes below the table) |
| Dynamic credentials (only metadata stored, secret fetched when the connection opens) | shipped (partial) | VAULT-102 | P0 | Resolved at connect time, never cached to disk |
| Credentials assigned by name so a shared file carries no personal secret | shipped by design | VAULT-101, UI_SPEC §7 | P0 | Local override layer; files never hold secrets |
| Copy username / password from a context menu | won't (password) | VAULT-101 amendment (GA2 G34) | — | Copy username is fine; passwords are released only into a prompt on the bound host |
| Password generator, strength meter, password analyzer | won't | — | — | Password-manager territory; use VAULT-102 |
| Save external credential documents as Royal documents | won't | — | — | Copies secrets out of the password manager |
| Embedded private keys in documents, export embedded keys | won't | — | — | No secrets in files (UI_SPEC §7) |
| **Documents, sharing, teams** | | | | |
| Document encryption, password protection, encryption password in Keychain, Touch ID | different by design | VAULT-001, VAULT-002, VAULT-003 | P0 / P1 | Our session files hold no secrets, so they need no encryption; secrets live in the OS keychain |
| Lockdown (block password access or changes) | roadmap | POL-001, SESS-003 (read-only links) | P1 | |
| Shared documents with multi-user sync and merge over a network share or Dropbox, no database | roadmap | SESS-003, SESS-108 | P0 / P1 | Linked TOML folders (git, share, synced folder); files are the truth, no two-way merge |
| Per-user overrides on shared connections (favorites, expansion state, settings) | roadmap | SESS-003, VAULT-101 | P0 | Local override layer in SQLite |
| Royal Server document hosting | partly covered | SESS-108 | P1 | Read-only linked sources over HTTPS/SFTP; we will not ship a server |
| Documents interchangeable across Windows, macOS, iOS, Android | shipped by design | SESS-003 | P0 | Same TOML on all three desktop OSes; no mobile client planned |
| Multiple documents open at once | shipped by design | SESS-003 | P0 | Several linked folders in one tree |
| Import Royal TS documents | roadmap | SESS-008 | P1 | Royal TS parser not started |
| **Connection management** | | | | |
| Connection templates with replacement tokens; new and ad hoc connections from a template | **new** | **SESS-117** | P1 | WS-001 templates are layouts, not session settings |
| Bulk add (many connections in one step) | **new** (from a list) / roadmap (CSV) | **SESS-117**, SESS-007 | P1 / P0 | Paste a host list or range → N sessions through a template |
| Bulk edit | roadmap | SESS-002 | P0 | Open hole |
| Custom properties and custom fields | **new** | **SESS-116** | P1 | Site, asset tag, vendor, rack; searchable; `${field}` variables |
| Notes per object (HTML notes) | shipped (field) / roadmap (runbooks) | `sessions::Entry.notes`, AUTO-106 | P2 | Plain notes field exists in the store; Markdown runbooks P2 |
| To-do items | won't | — | — | Out of scope; notes and runbooks cover it |
| Favorites, colourised entries, built-in and custom icons, theme-adaptive colours | shipped (partial) / roadmap | SESS-002, SESS-105, APP-002 | P0 / P2 | |
| Sorting by up to three criteria | roadmap (minor) | SESS-001 | P0 | Polish item, no own row |
| Restore deleted objects with a retention period | **new** | **SESS-119** | P1 | APP-104 restores whole snapshots; this restores single items |
| Connect / disconnect every connection in a folder (with subfolders) | roadmap | SESS-102, TERM-003 (bulk ops, GA2) | P0 | |
| Ad hoc connections, ad hoc history, auto clean-up, keep by dragging into the tree | shipped (partial) | SESS-004, SESS-002 (recent) | P0 | |
| Protocol handlers (`ssh://`, `telnet://`, `rdp://`, `vnc://`) and an app URI scheme | partial | SESS-004, SESS-103, API-101 | P0 / P1 | `ssh://` today; other schemes are a SESS-004 amendment |
| Open `.vncloc` / `.webloc` files, drag a web link into the tree | roadmap (partial) | SESS-111, PROTO-008 | P2 | |
| "Connect with options" (one-off credential or mode override) | **new** | **SESS-118** | P1 | Identity strip must show the override |
| Imports: CSV, mRemote, RDM, KeePass/1Password/LastPass | roadmap | SESS-007, SESS-107, VAULT-102 | P0 / P1 | Password-manager items are referenced, never copied in |
| Imports: RDP files, Screen Sharing files, iTerm2, RDCMan, Jump Desktop, vSSH, CoRD | **new** (RDP files, RDCMan, iTerm2, `.vnc`/`.vncloc`) | **SESS-120** | P2 | Jump Desktop, vSSH and CoRD are niche or discontinued: skipped |
| Import AWS EC2 instances | roadmap | SESS-110 | P2 | A dynamic folder running the user's own `aws` CLI; no cloud SDK in the core |
| Dynamic folders (scripts in Bash, Python, PowerShell…, on demand or on load); RoyalJSON format | roadmap | SESS-110 | P2 | Consider accepting RoyalJSON-shaped output so existing scripts port; never run on load for linked/untrusted files without consent |
| Port-check state of each connection in the navigation panel | roadmap | SESS-112 | P1 | On demand only; Royal appears to poll, we keep idle at 0 % |
| **Tasks and automation** | | | | |
| Command tasks (run a local command/script with tokens; samples: ping, traceroute) | **new** + shipped (tools) | **SESS-115**, TOOL-001 | P1 | No secret tokens (GA2: mRemoteNG `%PASSWORD%` is the anti-pattern) |
| Command tasks before connect / after disconnect (e.g. VPN) | roadmap | SESS-114 | P2 | |
| Key sequence tasks (send keystrokes to one or many sessions) | roadmap | AUTO-001, AUTO-002, AUTO-003 | P1 / P0 | Snippets + Run-on-N; broadcast ships after Run-on-N |
| Key sequence tasks after connecting | **new** + roadmap | **AUTO-107**, SSH-101 | P1 / P0 | Login scripts wait for a prompt before sending (GA2 §5, now added) |
| Replacement tokens for connection properties and custom fields | roadmap | SESS-109 (+ SESS-116) | P1 | |
| Replacement tokens for credentials | won't | — | — | Secrets never become variables |
| AppleScript (create/modify documents, open/close connections) | roadmap (cross-platform) | API-001, API-101 | P2 / P1 | Same reach through a per-user CLI/IPC on all three OSes; AppleScript itself is macOS-only |
| **Secure gateway and tunnels** | | | | |
| SSH tunnels for RDP, VNC, SSH, Telnet without external apps | roadmap | TUN-101, SSH-009 | P1 / P0 | |
| Nested tunnels through several gateways | shipped (partial) | SSH-009 | P0 | ProxyJump chains, each hop verified |
| Gateway failover | **new** | **SSH-112** | P2 | Ordered alternatives, never a silent switch to a direct path |
| On-demand gateway use | unclear | — | — | The page gives no detail; if it means "direct first, gateway if that fails", we would not copy it silently (see SSH-112 notes) |
| MFA prompts on the gateway, key-file auth, known_hosts check, cipher settings, IPv6 | shipped (partial) / roadmap | SSH-003, SSH-004, SSH-008, SSH-106, SSH-001 | P0 | |
| Toolbar item listing active tunnels | shipped (partial) | TUN-001 (`tunnels_view.rs`) | P0 | |
| Centralised logging of tunnelled connections (Royal Server) | won't (server) | SAFE-102 | P1 | Local, append-only audit log instead |
| **Terminal (iTerm2-based)** | | | | |
| Fonts, ANSI palette, colour preset import/export | shipped (partial) / roadmap | APP-002, TERM-019 | P0 | Scheme export is part of APP-002's import/export |
| Key mappings, keyboard behaviour, scrollback length | roadmap | APP-009, TERM-016, TERM-005 | P0 | |
| Session logs with a log dashboard (view, search, export) | roadmap | TERM-014, TOOL-002 | P0 / P1 | |
| X11 forwarding, encoding and terminal type, keepalives | roadmap / partial | SSH-018, TERM-016, SSH-001 | P1 / P0 | |
| Triggers, shell integration | roadmap | AUTO-101, TERM-010, TERM-011 | P1 / P0 | |
| **User interface** | | | | |
| Auto-hiding navigation panel, full screen | roadmap | APP-003 (chrome levels / Focus) | P0 | |
| Tab colours and icons, rearrange, drag out to a window, split tabs | shipped (partial) / roadmap | TERM-003, TERM-004, APP-001, SESS-105 | P0 | |
| Customisable toolbar | won't | — | — | No permanent toolbar row (REQUIREMENTS §4); the command bar (DES-006) can be pinned or hidden |
| Dark mode | shipped (partial) | APP-002 | P0 | Plus light and high contrast |
| Dashboards (folder dashboard with search, filter, columns) | partial | hosts home (DES-007), SESS-112, SESS-113 | P1 | No own row; the home view plus smart folders |
| Overview of all active connections | roadmap | TERM-003 (Open view), TERM-120 | P0 | |
| Live thumbnails on tab hover / overview screenshots | won't (thumbnails) | TERM-120 | — | Background tabs never render (ENGINEERING_RULES §4); tile view is the live alternative |
| Keep remotely disconnected tabs open; reconnect on wake | shipped (partial) | SSH-012 | P0 | |
| Reopen the last session's connections at startup | roadmap | WS-001 | P0 | Cold tabs; PROD never auto-connects |
| Searchable properties / settings | shipped (partial) | APP-007 | P0 | |
| Configurable double-click actions | roadmap (minor) | APP-007 | P0 | A setting, no own row |
| Application log viewer tab | roadmap | APP-106 | P1 | Opt-in, redacted |
| Multi-language UI | **new** | **APP-111** | P2 | Open question in UI_REVIEW_R1 ("which languages ship") |
| Touch Bar | won't | — | — | Hardware Apple has dropped; macOS-only |
| News tab | won't | — | — | Network content nobody asked for; "What's new" comes from signed update metadata (UPD-001) |
| Automatic and manual update checks | roadmap | UPD-001 | P0 | Consent first, signed, no tracking |
| **Pricing** | | | | |
| Free tier capped at 10 connections / 10 credentials / 1 document; paid licence | won't | — | — | Free forever, no caps (ENGINEERING_RULES §3, REQUIREMENTS §3) |

LastPass: Royal supports it; VAULT-102 does not. We have not evaluated its CLI (`lpass`). If users ask, it can be one more provider
in VAULT-102 with the same structured-args and executable-trust rules. No row added.

Royal's file-transfer list also names "custom SFTP commands" without detail; it is left unmapped.

## Added in this pass (status `planned`)
| Id | Tier | One line |
|---|---|---|
| SESS-115 | P1 | External tools: run a local program for the selected session with `${host}`/`${port}`/`${user}` (from GA2 §5) |
| AUTO-107 | P1 | Login scripts: wait-for-prompt → send steps after connect, secrets only as vault refs (from GA2 §5) |
| SESS-116 | P1 | Custom fields per session/folder: typed, inherited, searchable, usable as variables; never secrets |
| SESS-117 | P1 | Session templates + bulk add from a host list or range |
| SESS-118 | P1 | Connect with options: one-off override of user/credential/jump host, shown in the identity strip |
| SESS-119 | P1 | Recently deleted: bounded local trash for sessions/folders with restore |
| SESS-120 | P2 | Import RDCMan `.rdg`, iTerm2 profiles, `.rdp` / `.vnc` / `.vncloc` files |
| SSH-112 | P2 | Jump-host failover: ordered alternative bastions, each verified, used one is shown |
| TOOL-104 | P2 | mDNS/DNS-SD browser for SSH/SFTP/VNC/RDP services on the local link, on demand |
| APP-111 | P2 | UI localisation: externalised strings, English default, community translations |

**Amendments suggested, not applied** (existing rows are left as they are; lead decides):
- SESS-004: also handle `telnet://`, `sftp://`, `rdp://`, `vnc://` (each opens the interpreted card, never connects straight away).
- SESS-110: accept RoyalJSON-shaped output from dynamic-folder scripts.
- SESS-008: the Royal TS half (`.rtsz`) should cover templates and credential *names* only (Royal documents may hold encrypted passwords; never import them).

## What we deliberately won't copy
- **Secrets inside documents** (document encryption, embedded private keys, exporting embedded keys, saving password-manager items as local documents).
  Our rule is no secrets in files at all (UI_SPEC §7, ENGINEERING_RULES §5): files carry keychain references, so a shared folder or git repo can never leak a key.
- **Credential tokens, password copy, web form auto-fill.** Turning a password into a command-line token or clipboard text, or typing it into a web page,
  is the leak path we avoid. Secrets are released only into an authentication or prompt step on the bound host.
- **Password generator, strength meter, analyzer.** These belong to the password manager the user already has (VAULT-102). Copying them adds attack surface and no workstation value.
- **A server component** (Royal Server: gateway, document hosting, central logging, Windows management views). A mandatory or bundled server goes against "local-first, no mandatory server".
  Teams share through linked folders and git (SESS-003, SESS-108); any bastion the user already runs works as a jump host.
- **TeamViewer and other account-bound proprietary connection types.** They need a vendor account and closed SDKs. SESS-115 can launch the vendor's own client.
- **Customisable toolbar, Touch Bar, news tab, hover thumbnails.** Each one breaks a rule: no permanent toolbar row; no macOS-only hardware; no network calls the user didn't ask for;
  background tabs never render.
- **Background port-check polling.** Health is checked on demand (SESS-112) so the idle cost stays at 0 %.
- **Editions and caps.** Royal's free tier stops at 10 connections; MyTerm has no editions, licences or limits.

## Could not verify
- Royal's pages are marketing lists. "On-demand gateway use" and "custom SFTP commands" have no detail: the first mapping is a guess, the second is unmapped.
- We did not check whether Royal's port-check runs on a timer; "polls" above is an inference from "monitoring of connection state".
- Nothing here was run. All MyTerm statuses come from `docs/features.toml` as of commit `a8111c0`.
