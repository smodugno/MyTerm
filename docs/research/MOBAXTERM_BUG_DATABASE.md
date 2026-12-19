# MobaXterm bug database (T1.2)

Research date: 2026-11-27. Scope: public evidence of MobaXterm defects and pain points, each mapped to a MyTerm regression requirement. Machine-readable fragment: [`data/mobaxterm_bugs.toml`](data/mobaxterm_bugs.toml) (to be merged into `docs/bugs.toml`). Ranked pain points: [`USER_PAIN_POINTS.md`](USER_PAIN_POINTS.md).

## Method and limits

- **Primary source: Mobatek's official version history** (Home edition download page, versions 1.0 (2008) to 26.6 (2026-10-25)), fetched and read in full. A fix listed there proves the bug class existed; those entries are `historical_fixed` with `report_date` = the release date of the fix (earliest public evidence) and `affected_version` = "< fix version".
- **CVE records** (NVD and aggregators). CVE IDs from 2026 come from the vendor's release notes and were not cross-checked against NVD for every ID.
- **Institutional and vendor documentation** (Alliance Canada, University of Hawaii, NeSI, Mobatek docs as quoted in search snippets): these describe behaviour their staff reproduced for their users, so they are treated as `confirmed`.
- **Community reports** (Reddit, Stack Overflow, Super User, LinuxQuestions, vendor forums, GitHub). reddit.com, stackoverflow.com and superuser.com refused automated fetching, so these were read **through search-engine snippets or mirrors only**. They are marked `unverified` unless they are corroborated elsewhere, and the record says "via search index". Question dates for those pages were not visible and are left blank, not guessed.
- Vendor communities: searches of Check Point CheckMates and CyberArk communities returned **no MobaXterm-specific defect threads**. Bastion/PAM evidence comes from BeyondTrust and the HPC MFA documentation. This is a gap, not evidence of absence.
- Stopping rule: the last three completed searches (serial break signal, antivirus/slow startup, large-output speed) added no new MobaXterm-specific defects. After that the shared web-search budget ran out, so two planned searches (CJK/UTF-8 rendering, 'Software caused connection abort' idle drops) were not run. Topics that would most benefit from a follow-up search are Unicode/CJK rendering, RDP multi-monitor reports from users (only vendor fixes are listed here), and CyberArk PSM-specific reports.
- Copyright: everything is paraphrased. Vendor changelog lines are summarised, not copied.
- "Reproduction steps" are as reported, or inferred from the fix note when the vendor gives only a one-line description. "Possible root cause" is our hypothesis unless the vendor states it. Nothing here was reproduced by us.
- Every record has **test status: not implemented**. Every record maps to a regression requirement (`REG-001`…`REG-025` existing, `REG-026`…`REG-057` new).

## Summary

Total records: **140**

| Verification | Count |
|---|---|
| confirmed | 9 |
| historical_fixed | 105 |
| unresolved | 0 |
| unverified | 15 |
| server_side | 3 |
| user_config | 4 |
| os_limitation | 2 |
| feature_request | 2 |

| Severity | Count |
|---|---|
| critical | 14 |
| high | 46 |
| medium | 62 |
| low | 18 |

### New regression requirements

| ID | Title | Expected | Guards |
|---|---|---|---|
| REG-026 | File browser identity binding | The file browser is bound to an explicit host+identity shown in the UI; nested ssh, duplicate sessions to one host and login-script output never make it list or write on a different host than labelled. | MOBA-023, MOBA-024, MOBA-025, MOBA-026 |
| REG-027 | Host-key verification on every connection | Every transport (terminal, SFTP, tunnels, jump hops, reconnects) verifies the host key against the same store; unknown or changed keys block the connection and nothing is silently accepted. | MOBA-050, MOBA-051 |
| REG-028 | Authentication cancel safety | Cancelling any credential prompt aborts that connection attempt cleanly and never sends a placeholder, cached or partial secret to the server. | MOBA-039 |
| REG-029 | Secret input masking | Password, passphrase and OTP input is masked in every state (window hidden, minimized, detached, broadcast) and never echoed into the terminal or logs. | MOBA-038 |
| REG-030 | Agent and key-source consent | A disabled agent, Pageant bridge or agent-forwarding option is never queried or used; toggling it off takes effect for new and reconnected sessions. | MOBA-045, MOBA-046 |
| REG-031 | Crypto correctness known-answer tests | Signature, KEX and cipher paths pass known-answer and interop tests (RSA-SHA2 padding, RFC 6979 or random ECDSA nonces incl. P-521) with and without CPU crypto acceleration. | MOBA-052, MOBA-053, MOBA-054 |
| REG-032 | Secret hygiene in memory and at rest | Keys and passwords are zeroized after use; anything stored is in the OS keychain only, with no deterministic ciphertext and no reversible app-level encryption. | MOBA-055, MOBA-056, MOBA-057 |
| REG-033 | URI handler and launch-argument injection | Crafted MyTerm:// links, .session files or CLI arguments cannot run commands or inject options; unknown targets are refused and nothing is shell-interpolated. | MOBA-058, MOBA-059 |
| REG-034 | Embedded listeners secure by default | Built-in servers and forwarders (X11, TFTP/FTP/Telnet if any, gateway forwards) are off by default, bind loopback, require auth/access control and are root-jailed against path traversal. | MOBA-063, MOBA-064, MOBA-065, MOBA-066 |
| REG-035 | Windows library loading and installer hardening (windows only) | The app, helpers and installer load libraries only from safe directories, never from CWD or user-writable paths, and install/uninstall actions cannot be hijacked for privilege escalation. | MOBA-067, MOBA-068 |
| REG-036 | Paste and clipboard safety | Multi-line or large pastes ask before sending (also in broadcast), are chunked with backpressure, honour bracketed paste, never freeze when the clipboard owner hangs, and the clipboard changes only on explicit copy. | MOBA-088, MOBA-089, MOBA-090, MOBA-091, MOBA-093, MOBA-094, MOBA-095 |
| REG-037 | Long-uptime memory soak | After 24 h with hidden/detached tabs and repeated large pastes, resident memory returns to within a fixed bound of baseline and the UI stays responsive. | MOBA-096, MOBA-097 |
| REG-038 | Idle and waiting-state CPU | Idle sessions, reconnect prompts and modal waits consume ~0 % CPU (no busy loops or polling timers). | MOBA-098, MOBA-099 |
| REG-039 | Legacy SSH interoperability | Servers offering only legacy algorithms (ssh-rsa, dh-group1/14-sha1, CBC) connect via an explicit per-host legacy opt-in with a clear warning; failures name the missing algorithm accurately. | MOBA-071, MOBA-072 |
| REG-040 | Keyboard input mapping matrix | AltGr and international layouts, Home/End, Shift/Ctrl+arrows, function keys and Backspace (DEL vs ^H, configurable) produce the expected bytes in terminal, RDP and X11; keys consumed by UI never leak into the terminal. | MOBA-080, MOBA-081, MOBA-082, MOBA-083, MOBA-084, MOBA-085 |
| REG-041 | Mouse reporting override | When a remote app enables mouse tracking or the alternate screen, a modifier (e.g. Shift) still allows local selection and scrollback; tmux mouse mode works without extra settings. | MOBA-086, MOBA-087 |
| REG-042 | Unicode in UI fields, names and titles | Session names, tab titles, key/startup paths and install/profile directories containing non-ASCII text work and display correctly on every platform. | MOBA-079 |
| REG-043 | Authentication prompt visibility | Credential and MFA prompts are rendered in-pane for their connection, never hidden behind other windows or fullscreen sessions, never overlap, and never freeze broadcast input. | MOBA-032, MOBA-035, MOBA-036, MOBA-037 |
| REG-044 | Remote-edit identity | Remote files opened for editing are tracked by host+identity+full path; two files with the same name from different paths or hosts never cross-save, and no spurious rename prompts appear. | MOBA-131, MOBA-132 |
| REG-045 | Transfer metadata fidelity | Transfers preserve size (>4 GiB), permissions, timestamps (incl. leap days), empty directories and symlink semantics exactly as configured, verified by fixtures. | MOBA-014, MOBA-015, MOBA-016, MOBA-017, MOBA-018 |
| REG-046 | X11 forwarding | X11 forwarding works direct, via proxy and via jump host, uses untrusted mode with xauth cookies by default, handles a missing DISPLAY, and reports cookie/auth mismatches with an actionable message. | MOBA-114, MOBA-115, MOBA-116, MOBA-117 |
| REG-047 | Serial device lifecycle | Unplugging/replugging a USB-serial adapter (incl. COM renumbering) gives a clear state and reconnect path; break signals and line settings are sent and displayed correctly. | MOBA-133, MOBA-134, MOBA-135 |
| REG-048 | Vault reset preserves non-secret data | Locking, changing or resetting the vault/master password never deletes or blanks non-secret data (sessions, macros, snippets) and is never prompted when no secrets are stored. | MOBA-126, MOBA-127 |
| REG-049 | Window placement across monitor changes | Main, detached and editor windows always reopen on a visible monitor after monitor removal, rearrangement or negative coordinates. | MOBA-121 |
| REG-050 | No artificial limits at scale | There are no caps on sessions, tunnels or macros; 10k saved sessions load and search within the performance budget. | MOBA-139 |
| REG-051 | Cross-platform feature parity | The P0 feature acceptance suite runs and passes on macOS, Windows and Linux CI. | MOBA-140 |
| REG-052 | Update integrity | An update never removes the old install before the new one is verified, never downgrades or switches channel, and never restarts over live sessions. | MOBA-136, MOBA-137, MOBA-138 |
| REG-053 | Terminal mode reset after abnormal exit | When a transport or child dies mid-session, the pane resets alternate screen, mouse, bracketed-paste and keypad modes and shows the exit cause; the local terminal is not left garbled. | MOBA-078 |
| REG-054 | Network topology matrix | Connections work for IPv4-only, IPv6-only and dual stack, short hostnames, SOCKS/HTTP proxy plus jump host, ProxyCommand (e.g. AWS SSM) and per-hop credentials. | MOBA-112, MOBA-113 |
| REG-055 | Settings scope isolation | Per-session overrides never leak into defaults or other sessions, and clearing an override restores the inherited value. | MOBA-128 |
| REG-056 | Dependency vulnerability gate | CI fails when a bundled or linked dependency has a known vulnerability (cargo audit/deny + SBOM for bundled binaries). | MOBA-069 |
| REG-057 | Deterministic teardown | Closing a tab cancels its transfers, channels and helper processes within a bounded time and prompts at most once. | MOBA-011 |

### Coverage of existing requirements

| ID | Title | Records |
|---|---|---|
| REG-001 | SFTP initialization freeze | MOBA-002, MOBA-003, MOBA-005, MOBA-007 |
| REG-002 | Slow SFTP blocks UI | MOBA-001, MOBA-009, MOBA-021 |
| REG-003 | File corruption | MOBA-012, MOBA-013, MOBA-022 |
| REG-004 | Rapid tab switching | MOBA-027, MOBA-028, MOBA-029 |
| REG-005 | Terminal resizing | MOBA-073, MOBA-074, MOBA-075, MOBA-076 |
| REG-006 | Network interruption | MOBA-006, MOBA-103, MOBA-104, MOBA-106, MOBA-107 |
| REG-007 | SSH agent recovery | MOBA-041, MOBA-043, MOBA-044, MOBA-047, MOBA-048, MOBA-049 |
| REG-008 | Duplicate authentication | MOBA-030, MOBA-031, MOBA-033, MOBA-034, MOBA-040, MOBA-042 |
| REG-009 | Large terminal output | (none found in this pass) |
| REG-010 | Remote editor conflict | (none found in this pass) |
| REG-011 | RDP keyboard focus | MOBA-092, MOBA-118, MOBA-120 |
| REG-012 | Tunnel lifecycle | MOBA-109, MOBA-110, MOBA-111 |
| REG-013 | Configuration persistence | MOBA-122, MOBA-124, MOBA-125, MOBA-130 |
| REG-014 | Malicious terminal sequences | MOBA-061, MOBA-062, MOBA-070 |
| REG-015 | Session isolation | MOBA-004, MOBA-010, MOBA-100, MOBA-101, MOBA-102 |
| REG-016 | Path handling | MOBA-019, MOBA-020 |
| REG-017 | SFTP unavailable | MOBA-008 |
| REG-018 | Sleep and wake | MOBA-105, MOBA-108 |
| REG-019 | Windows PTY compatibility | MOBA-077 |
| REG-020 | Linux display environments | (none found in this pass) |
| REG-021 | High-DPI environments | MOBA-119 |
| REG-022 | Credential storage unavailable | MOBA-123 |
| REG-023 | Cross-platform path differences | (none found in this pass) |
| REG-024 | Application crash recovery | (none found in this pass) |
| REG-025 | Untrusted import files | MOBA-060, MOBA-129 |

## Index

| ID | Title | Verification | Severity | Regression |
|---|---|---|---|---|
| [MOBA-001](#moba-001) | SFTP browser operations were synchronous and blocked other features | historical_fixed | high | REG-002 |
| [MOBA-002](#moba-002) | Freeze after three failed SFTP authentication attempts | historical_fixed | high | REG-001 |
| [MOBA-003](#moba-003) | Random 5-10 s SSH freezes with lost keystrokes; disabling SSH browser helped | unverified | high | REG-001 |
| [MOBA-004](#moba-004) | Whole application stops responding; recovers after killing the session | unverified | high | REG-015 |
| [MOBA-005](#moba-005) | SSH browser stays blank with loading cursor; uploads stuck at 0 % | unverified | high | REG-001 |
| [MOBA-006](#moba-006) | SFTP side browser disconnects while SSH terminal stays up | unverified | medium | REG-006 |
| [MOBA-007](#moba-007) | SFTP upload fails when started immediately after connecting | historical_fixed | medium | REG-001 |
| [MOBA-008](#moba-008) | SSH browser shows empty entries when server MaxSessions=1 | historical_fixed | medium | REG-017 |
| [MOBA-009](#moba-009) | Browsing window freezes app when opening archives as folders | historical_fixed | medium | REG-002 |
| [MOBA-010](#moba-010) | Freeze when closing an SSH tab while SFTP browser follows the path | historical_fixed | high | REG-015 |
| [MOBA-011](#moba-011) | Delayed close of SSH sessions with 'SCP transfer in progress' message | historical_fixed | low | REG-057 |
| [MOBA-012](#moba-012) | Symlink downloads produce truncated files | historical_fixed | critical | REG-003 |
| [MOBA-013](#moba-013) | ASCII-mode SFTP downloads could corrupt files | historical_fixed | high | REG-003 |
| [MOBA-014](#moba-014) | SCP browser mishandled files larger than 4 GB | historical_fixed | high | REG-045 |
| [MOBA-015](#moba-015) | File permissions lost when 'Preserve file dates' was checked | historical_fixed | medium | REG-045 |
| [MOBA-016](#moba-016) | Multi-file upload stuck when preserve-dates enabled | historical_fixed | medium | REG-045 |
| [MOBA-017](#moba-017) | Wrong file dates (wrong year, leap day) and errors for long paths | historical_fixed | medium | REG-045 |
| [MOBA-018](#moba-018) | Empty directories not downloaded via SFTP browser | historical_fixed | medium | REG-045 |
| [MOBA-019](#moba-019) | Freeze on unusual paths such as /usr//../ | historical_fixed | medium | REG-016 |
| [MOBA-020](#moba-020) | SCP folder upload over an existing same-name folder | historical_fixed | medium | REG-016 |
| [MOBA-021](#moba-021) | SFTP panel struggles with large uploads (review complaint) | unverified | medium | REG-002 |
| [MOBA-022](#moba-022) | Download problems reported with 23.6; site recommends 23.5 | unverified | medium | REG-003 |
| [MOBA-023](#moba-023) | SSH browser followed the wrong terminal when the same session was open twice | historical_fixed | critical | REG-026 |
| [MOBA-024](#moba-024) | SCP browser 'Follow terminal' followed only the first of two identical sessions | historical_fixed | critical | REG-026 |
| [MOBA-025](#moba-025) | After nested ssh (A to B) the file browser stays on host A | confirmed | critical | REG-026 |
| [MOBA-026](#moba-026) | Follow terminal broken by login-script output (byobu) | unverified | medium | REG-026 |
| [MOBA-027](#moba-027) | SSH browser empty after quick tab switching with Follow terminal | historical_fixed | high | REG-004 |
| [MOBA-028](#moba-028) | Follow terminal folder issues with remote monitoring enabled | historical_fixed | medium | REG-004 |
| [MOBA-029](#moba-029) | Follow SSH path is experimental; view goes stale after switching tabs | confirmed | medium | REG-004 |
| [MOBA-030](#moba-030) | SFTP side browser opens a second connection, forcing a second MFA prompt | confirmed | high | REG-008 |
| [MOBA-031](#moba-031) | Sidebar folder navigation and transfers trigger further MFA requests | confirmed | high | REG-008 |
| [MOBA-032](#moba-032) | Hidden MFA (Duo) windows behind other windows cause indefinite hangs | confirmed | high | REG-043 |
| [MOBA-033](#moba-033) | SSH key passphrase requested twice (64-bit mode) | historical_fixed | medium | REG-008 |
| [MOBA-034](#moba-034) | Tunnel proxy password requested twice, or when no auth needed | historical_fixed | medium | REG-008 |
| [MOBA-035](#moba-035) | Overlapping password and save-password prompts | historical_fixed | medium | REG-043 |
| [MOBA-036](#moba-036) | MultiExec freeze with keyboard-interactive auth on several sessions to one host | historical_fixed | high | REG-043 |
| [MOBA-037](#moba-037) | Dialogs hidden behind main window or fullscreen RDP | historical_fixed | medium | REG-043 |
| [MOBA-038](#moba-038) | Login prompt characters unmasked when MobaXterm was hidden | historical_fixed | high | REG-029 |
| [MOBA-039](#moba-039) | Cancelled SFTP auth sent a password anyway (CVE-2022-38337); Cancel did not abort | historical_fixed | critical | REG-028 |
| [MOBA-040](#moba-040) | SSH browser switched to SCP during keyboard-interactive login without 2FA | historical_fixed | low | REG-008 |
| [MOBA-041](#moba-041) | SFTP authentication issues after many SSH keys used | historical_fixed | medium | REG-007 |
| [MOBA-042](#moba-042) | SFTP browser in parallel with SSH fails through a PAM bastion | unverified | high | REG-008 |
| [MOBA-043](#moba-043) | SSH agent failed with keys larger than 2048 bits | historical_fixed | medium | REG-007 |
| [MOBA-044](#moba-044) | MobAgent/PuTTY agent 64-bit OpenSSH key requests broken | historical_fixed | medium | REG-007 |
| [MOBA-045](#moba-045) | Pageant keys used although Pageant/MobAgent disabled | historical_fixed | high | REG-030 |
| [MOBA-046](#moba-046) | SSH agent forwarding stayed enabled after being unchecked | historical_fixed | high | REG-030 |
| [MOBA-047](#moba-047) | ssh-agent/ssh-pageant did not restart after MobaXterm was killed | historical_fixed | medium | REG-007 |
| [MOBA-048](#moba-048) | Embedded agent Close button quit the agent instead of hiding it | historical_fixed | low | REG-007 |
| [MOBA-049](#moba-049) | SCP-mode SSH session using agent closed right after authentication | historical_fixed | medium | REG-007 |
| [MOBA-050](#moba-050) | No remote host-key check for SFTP connections (CVE-2022-38336) | historical_fixed | critical | REG-027 |
| [MOBA-051](#moba-051) | Host keys taken from PuTTY store, conflicting with MobaXterm's own | historical_fixed | high | REG-027 |
| [MOBA-052](#moba-052) | ECDSA P-521 signatures used biased deterministic nonces (CVE-2024-31497) | historical_fixed | critical | REG-031 |
| [MOBA-053](#moba-053) | RSA SHA-2 signature zero-padding bug | historical_fixed | medium | REG-031 |
| [MOBA-054](#moba-054) | SSH failures caused by hardware-accelerated encryption | historical_fixed | high | REG-031 |
| [MOBA-055](#moba-055) | SSH keys and passphrases readable from process memory (CVE-2019-7690) | historical_fixed | high | REG-032 |
| [MOBA-056](#moba-056) | Saved passwords encrypted with all-zero IV (CVE-2025-0714) | historical_fixed | high | REG-032 |
| [MOBA-057](#moba-057) | Stored credentials extractable by public tooling | confirmed | high | REG-032 |
| [MOBA-058](#moba-058) | mobaxterm: URI handler argument injection (CVE-2019-13475) | historical_fixed | critical | REG-033 |
| [MOBA-059](#moba-059) | Protocol handler command injection (CVE-2019-16305) | historical_fixed | critical | REG-033 |
| [MOBA-060](#moba-060) | Buffer overflow in session file username field (CVE-2019-25741) | confirmed | critical | REG-025 |
| [MOBA-061](#moba-061) | Rapid tab-title changes hang the GUI (CVE-2021-28847) | historical_fixed | high | REG-014 |
| [MOBA-062](#moba-062) | MoTTY terminal emulator flaw (CVE-2015-5309) | historical_fixed | high | REG-014 |
| [MOBA-063](#moba-063) | Embedded X11 server accepted connections without access control (CVE-2015-7244) | historical_fixed | critical | REG-034 |
| [MOBA-064](#moba-064) | Embedded Telnet server without authentication (CVE-2017-15376) | confirmed | critical | REG-034 |
| [MOBA-065](#moba-065) | TFTP/FTP servers allowed files outside their root (CVE-2017-6805) | historical_fixed | high | REG-034 |
| [MOBA-066](#moba-066) | SSH gateway forwards bound to all adapters instead of loopback | historical_fixed | high | REG-034 |
| [MOBA-067](#moba-067) | Library search-path / unused DLL loading vulnerabilities | historical_fixed | high | REG-035 |
| [MOBA-068](#moba-068) | MSI uninstall action local privilege escalation (CVE-2024-48200) | historical_fixed | high | REG-035 |
| [MOBA-069](#moba-069) | Bundled component vulnerabilities (OpenSSL, bash, OpenSSH, curl) | historical_fixed | high | REG-056 |
| [MOBA-070](#moba-070) | Remote monitoring crashed on long server messages; df output misparsed | historical_fixed | medium | REG-014 |
| [MOBA-071](#moba-071) | Legacy SSH handling bugs (ssh-rsa host key, wrong legacy message, dh-group14 assertion) | historical_fixed | high | REG-039 |
| [MOBA-072](#moba-072) | Network gear offering only legacy KEX/host-key algorithms | server_side | medium | REG-039 |
| [MOBA-073](#moba-073) | Resize requests from screen/tmux/reset not honoured | historical_fixed | medium | REG-005 |
| [MOBA-074](#moba-074) | Residual text after resize, lines truncated after minimize, characters lost on split | historical_fixed | medium | REG-005 |
| [MOBA-075](#moba-075) | Curses applications redraw incorrectly after wrap issues | historical_fixed | medium | REG-005 |
| [MOBA-076](#moba-076) | Resize had no effect in split mode with remote monitoring | historical_fixed | low | REG-005 |
| [MOBA-077](#moba-077) | Freeze when resizing a CMD/PowerShell session on Windows 10 | historical_fixed | high | REG-019 |
| [MOBA-078](#moba-078) | Garbled or broken local terminal after SSH CLI error exit | historical_fixed | medium | REG-053 |
| [MOBA-079](#moba-079) | Unicode problems in paths, fields, session names and tab titles | historical_fixed | medium | REG-042 |
| [MOBA-080](#moba-080) | AltGr and international layout key bugs | historical_fixed | medium | REG-040 |
| [MOBA-081](#moba-081) | Home/End, Shift+Arrow and function-key bugs (incl. Mosh, MultiExec) | historical_fixed | medium | REG-040 |
| [MOBA-082](#moba-082) | UI keystrokes leaking into terminal or stuck modifiers | historical_fixed | medium | REG-040 |
| [MOBA-083](#moba-083) | Backspace sends 0x08 regardless of remote tty erase setting | confirmed | low | REG-040 |
| [MOBA-084](#moba-084) | Clipboard managers' Ctrl+V paste fails in terminal | user_config | low | REG-040 |
| [MOBA-085](#moba-085) | Wrong keyboard layout in X11-forwarded apps | user_config | low | REG-040 |
| [MOBA-086](#moba-086) | tmux mouse/copy mode requires changing terminal settings | user_config | low | REG-041 |
| [MOBA-087](#moba-087) | Local selection/scroll lost when remote TUI enables mouse tracking/alt screen | server_side | medium | REG-041 |
| [MOBA-088](#moba-088) | Freeze when pasting while the clipboard owner is unresponsive | historical_fixed | high | REG-036 |
| [MOBA-089](#moba-089) | Paste confirmation dialog froze in MultiExec; not restored in detached tab | historical_fixed | high | REG-036 |
| [MOBA-090](#moba-090) | Oversized paste crash risk and pipe overflow | historical_fixed | high | REG-036 |
| [MOBA-091](#moba-091) | Bracketed paste of a password into OpenSSH prompt | historical_fixed | medium | REG-036 |
| [MOBA-092](#moba-092) | Keyboard paste delivered to the wrong terminal in detached mode | historical_fixed | critical | REG-011 |
| [MOBA-093](#moba-093) | Clipboard flushed by terminal search; clipboard unavailable during fast copy/paste | historical_fixed | low | REG-036 |
| [MOBA-094](#moba-094) | VNC sessions locked the clipboard | historical_fixed | medium | REG-036 |
| [MOBA-095](#moba-095) | Copied address from chat inserted a newline into host field | historical_fixed | low | REG-036 |
| [MOBA-096](#moba-096) | High memory after many long pastes or a terminal detached for hours | historical_fixed | high | REG-037 |
| [MOBA-097](#moba-097) | App becomes unresponsive after hours of use | unverified | high | REG-037 |
| [MOBA-098](#moba-098) | High CPU while the reconnection message waited for input | historical_fixed | medium | REG-038 |
| [MOBA-099](#moba-099) | Terminal CPU consumption high before 20.0 | historical_fixed | medium | REG-038 |
| [MOBA-100](#moba-100) | Closing sessions that share a gateway disconnected the remaining ones | historical_fixed | high | REG-015 |
| [MOBA-101](#moba-101) | Duplicated session with jump host closed when the original closed | historical_fixed | high | REG-015 |
| [MOBA-102](#moba-102) | Race when stopping a slow SSH session while another starts | historical_fixed | medium | REG-015 |
| [MOBA-103](#moba-103) | Reconnect issues with gateways (gateway not reconnected first; telnet/rsh via gateway) | historical_fixed | medium | REG-006 |
| [MOBA-104](#moba-104) | Scrollback erased on telnet/rlogin reconnect | historical_fixed | medium | REG-006 |
| [MOBA-105](#moba-105) | SSH disconnects after laptop sleep where PuTTY stays connected | unverified | medium | REG-018 |
| [MOBA-106](#moba-106) | Idle drops despite keepalive; setting only effective after restart | unverified | medium | REG-006 |
| [MOBA-107](#moba-107) | Potential freeze after restarting a terminal session | historical_fixed | medium | REG-006 |
| [MOBA-108](#moba-108) | Crash with SSH tunnels and gateways after sleep/hibernate | historical_fixed | high | REG-018 |
| [MOBA-109](#moba-109) | Tunnel auto-reconnect failed after a network cut | historical_fixed | high | REG-012 |
| [MOBA-110](#moba-110) | Tunnels started twice; app could not quit with half-started tunnel; pending after close | historical_fixed | high | REG-012 |
| [MOBA-111](#moba-111) | Tunnel concurrency bugs (parallel start, two remote forwards on one gateway, deletion indexing) | historical_fixed | medium | REG-012 |
| [MOBA-112](#moba-112) | IPv6 / short hostname / proxy+jump combination failures | historical_fixed | medium | REG-054 |
| [MOBA-113](#moba-113) | Jump-host credentials and 'Connect as' failures | historical_fixed | medium | REG-054 |
| [MOBA-114](#moba-114) | X11 forwarding failures (DISPLAY unset, via proxy, Xfixes off, Matlab arrow keys) | historical_fixed | medium | REG-046 |
| [MOBA-115](#moba-115) | 'X11 proxy: Authorisation not recognised' after sudo/su | user_config | low | REG-046 |
| [MOBA-116](#moba-116) | Snap-packaged apps cannot open forwarded display | server_side | low | REG-046 |
| [MOBA-117](#moba-117) | Copy to clipboard from TUI over X11 forwarding does not reach Windows | unverified | low | REG-046 |
| [MOBA-118](#moba-118) | RDP and terminal focus problems (app switching, detached windows, startup) | historical_fixed | high | REG-011 |
| [MOBA-119](#moba-119) | RDP DPI scaling and resolution errors | historical_fixed | medium | REG-021 |
| [MOBA-120](#moba-120) | RDP sessions closing or mis-sized (fit-to-window, early start, monitoring bar) | historical_fixed | medium | REG-011 |
| [MOBA-121](#moba-121) | Windows opening off-screen or on wrong monitor | historical_fixed | medium | REG-049 |
| [MOBA-122](#moba-122) | Session copied between trees lost if app closed right after | historical_fixed | high | REG-013 |
| [MOBA-123](#moba-123) | VNC/Telnet/FTP passwords lost after restart | historical_fixed | medium | REG-022 |
| [MOBA-124](#moba-124) | Config problems on synced (OneDrive) or non-writable locations | historical_fixed | medium | REG-013 |
| [MOBA-125](#moba-125) | New sessions not written to Bookmarks section | unverified | medium | REG-013 |
| [MOBA-126](#moba-126) | Master password reset deletes macro steps | unverified | medium | REG-048 |
| [MOBA-127](#moba-127) | Master password prompt logic bugs | historical_fixed | medium | REG-048 |
| [MOBA-128](#moba-128) | Per-session settings leaking into defaults or not resetting | historical_fixed | medium | REG-055 |
| [MOBA-129](#moba-129) | Import bugs (PuTTY % in username, .moba bookmarks) | historical_fixed | low | REG-025 |
| [MOBA-130](#moba-130) | MobaXterm.ini backups failed with some archivers | historical_fixed | low | REG-013 |
| [MOBA-131](#moba-131) | Remote editing of multiple files with the same name | historical_fixed | critical | REG-044 |
| [MOBA-132](#moba-132) | Spurious rename prompt and issues editing several remote files | historical_fixed | high | REG-044 |
| [MOBA-133](#moba-133) | Serial session display/config bugs (speed shown wrong, named pipes) | historical_fixed | low | REG-047 |
| [MOBA-134](#moba-134) | USB-serial adapter replug changes COM port and leaves session dead | os_limitation | medium | REG-047 |
| [MOBA-135](#moba-135) | Break signal unreliable over some USB-serial chipsets | os_limitation | medium | REG-047 |
| [MOBA-136](#moba-136) | MSI upgrade deleted old files without installing new ones | historical_fixed | high | REG-052 |
| [MOBA-137](#moba-137) | winget upgrade replaced Professional with Home edition | unverified | low | REG-052 |
| [MOBA-138](#moba-138) | Manual update check always reported outdated | historical_fixed | low | REG-052 |
| [MOBA-139](#moba-139) | Home edition caps: 12 sessions, 2 SSH tunnels, 4 macros | feature_request | medium | REG-050 |
| [MOBA-140](#moba-140) | No macOS or Linux version | feature_request | high | REG-051 |

## Records

### MOBA-001

**SFTP browser operations were synchronous and blocked other features**

- Source(s): [Mobatek release notes v6.6](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2013-11-11
- Affected version: < 6.6
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Connect, download or change directory in the SFTP browser on a slow server.
- Expected: SFTP work runs in the background; terminal and UI stay usable.
- Actual: Other features blocked while SFTP connected/downloaded/changed directory (vendor made SFTP asynchronous in 6.6).
- Possible root cause: SFTP I/O on the UI thread.
- Known workaround: Upgrade.
- MyTerm prevention: All file-browser I/O on cancellable async tasks off the UI thread; UI never awaits remote I/O.
- Regression test: REG-002 (Slow SFTP blocks UI); test status: not implemented

### MOBA-002

**Freeze after three failed SFTP authentication attempts**

- Source(s): [Mobatek release notes v11.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2019-01-20
- Affected version: < 11.1
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Open an SSH session whose SFTP browser authentication fails three times.
- Expected: SFTP reports an auth error; terminal unaffected.
- Actual: MobaXterm froze.
- Possible root cause: Unhandled auth-failure state in the SFTP connection path.
- Known workaround: Upgrade; disable SSH browser.
- MyTerm prevention: Explicit SFTP state machine with terminal error states; auth failure is a state, not a hang.
- Regression test: REG-001 (SFTP initialization freeze); test status: not implemented

### MOBA-003

**Random 5-10 s SSH freezes with lost keystrokes; disabling SSH browser helped**

- Source(s): [Reddit r/mobaxterm thread (via search index; page not fetched)](https://www.reddit.com/r/mobaxterm/comments/tc6fkk/how_to_troubleshoot_random_freezes_in_ssh_and/)
- Report date: 2022-03-12
- Affected version: unknown (2022 build)
- Verification: `unverified`; Severity: `high`
- Reproduction (as reported): Use SSH sessions normally; freezes occur randomly and at connection start.
- Expected: Terminal input is never lost; side features cannot freeze the terminal.
- Actual: Session freezes for seconds, keystrokes dropped; whole window shows busy cursor. One user reported setting SSH-browser type to None stopped startup freezes (single report).
- Possible root cause: Suspected coupling between SSH browser and terminal (user speculation).
- Known workaround: Set SSH-browser type to None (reported by one user).
- MyTerm prevention: Terminal input path independent of SFTP; input queue never drops bytes.
- Regression test: REG-001 (SFTP initialization freeze); test status: not implemented

### MOBA-004

**Whole application stops responding; recovers after killing the session**

- Source(s): [Stack Overflow q31473933 (via search index; page not fetched)](https://stackoverflow.com/questions/31473933/mobaxterm-screen-freezing)
- Report date: unknown (not visible to us)
- Affected version: unknown
- Verification: `unverified`; Severity: `high`
- Reproduction (as reported): Long-running SSH session; screen eventually freezes.
- Expected: A stuck session affects only its own tab.
- Actual: Screen freezes; restarting the session fixes it temporarily; another user saw the whole window hang with a wait cursor.
- Possible root cause: Unknown.
- Known workaround: Restart session.
- MyTerm prevention: Per-session tasks with panic isolation; UI thread never blocks on a session.
- Regression test: REG-015 (Session isolation); test status: not implemented

### MOBA-005

**SSH browser stays blank with loading cursor; uploads stuck at 0 %**

- Source(s): [Stack Overflow q74072100 (via search index; page not fetched)](https://stackoverflow.com/questions/74072100/mobaxterm-ssh-browser-doesnt-load-and-uploads-get-stuck-at-0)
- Report date: unknown (not visible to us)
- Affected version: unknown
- Verification: `unverified`; Severity: `high`
- Reproduction (as reported): Open SSH session; observe left-side browser; try an upload.
- Expected: Browser lists files or shows an explicit error with cause.
- Actual: Browser blank indefinitely; uploads at 0 %; switching SFTP to SCP did not help the reporter.
- Possible root cause: Unknown.
- Known workaround: None reported working.
- MyTerm prevention: Visible SFTP state (connecting/ready/failed + reason) with timeouts; transfers fail loudly.
- Regression test: REG-001 (SFTP initialization freeze); test status: not implemented

### MOBA-006

**SFTP side browser disconnects while SSH terminal stays up**

- Source(s): [Stack Overflow q66112396 (via search index; page not fetched)](https://stackoverflow.com/questions/66112396/mobaxterm-how-to-keep-sftp-connection-alive)
- Report date: unknown (not visible to us)
- Affected version: unknown
- Verification: `unverified`; Severity: `medium`
- Reproduction (as reported): Leave a session idle with the SFTP browser open.
- Expected: Browser shares the session's keepalive or reconnects transparently with clear status.
- Actual: Left SFTP panel disconnects while the terminal stays connected; vendor support suggested switching to SCP mode (per poster).
- Possible root cause: Separate SFTP connection without its own keepalive.
- Known workaround: Switch SSH-browser type to SCP (enhanced speed).
- MyTerm prevention: SFTP as a channel on the terminal's transport (when allowed), sharing keepalive and lifecycle.
- Regression test: REG-006 (Network interruption); test status: not implemented

### MOBA-007

**SFTP upload fails when started immediately after connecting**

- Source(s): [Mobatek release notes v22.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2022-03-04
- Affected version: < 22.0
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Connect and start an upload right away.
- Expected: Upload waits for SFTP ready, then runs.
- Actual: Upload failed.
- Possible root cause: Race between SFTP init and transfer start.
- Known workaround: Wait before uploading.
- MyTerm prevention: Transfers queue until the SFTP state machine reaches Ready.
- Regression test: REG-001 (SFTP initialization freeze); test status: not implemented

### MOBA-008

**SSH browser shows empty entries when server MaxSessions=1**

- Source(s): [Mobatek release notes v22.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2022-03-04
- Affected version: < 22.0
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Connect to a server with sshd MaxSessions 1.
- Expected: Clear message that no extra channel is available; terminal fine.
- Actual: Browser showed empty entries.
- Possible root cause: Browser needed an extra channel the server refused; error not surfaced.
- Known workaround: Upgrade.
- MyTerm prevention: Detect channel-open refusal and show a specific SFTP-unavailable state.
- Regression test: REG-017 (SFTP unavailable); test status: not implemented

### MOBA-009

**Browsing window freezes app when opening archives as folders**

- Source(s): [Mobatek release notes v25.4](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2025-11-28
- Affected version: < 25.4
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): In a browsing window, open an archive file as a folder.
- Expected: Archive opens or errors without blocking UI.
- Actual: MobaXterm froze.
- Possible root cause: Archive enumeration on UI thread.
- Known workaround: Upgrade.
- MyTerm prevention: No blocking I/O in UI handlers; archive browsing is not a P0 feature and must be async if added.
- Regression test: REG-002 (Slow SFTP blocks UI); test status: not implemented

### MOBA-010

**Freeze when closing an SSH tab while SFTP browser follows the path**

- Source(s): [Mobatek release notes v8.2](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2015-09-12
- Affected version: < 8.2
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Enable follow terminal folder; close the SSH tab.
- Expected: Tab closes; browser detaches.
- Actual: Application froze.
- Possible root cause: Teardown ordering between terminal and follower.
- Known workaround: Upgrade.
- MyTerm prevention: Deterministic teardown order with cancellation; browser holds no lock on terminal.
- Regression test: REG-015 (Session isolation); test status: not implemented

### MOBA-011

**Delayed close of SSH sessions with 'SCP transfer in progress' message**

- Source(s): [Mobatek release notes v26.2](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2026-04-03
- Affected version: < 26.2
- Verification: `historical_fixed`; Severity: `low`
- Reproduction (as reported): Close an SSH session after an SCP transfer.
- Expected: Session closes promptly or asks once about active transfers.
- Actual: Close delayed with a transfer-in-progress message.
- Possible root cause: Transfer state not cleaned up on completion.
- Known workaround: Upgrade.
- MyTerm prevention: Bounded-time teardown; transfer registry is authoritative.
- Regression test: REG-057 (Deterministic teardown); test status: not implemented

### MOBA-012

**Symlink downloads produce truncated files**

- Source(s): [Mobatek release notes v26.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2026-02-06
- Affected version: < 26.0
- Verification: `historical_fixed`; Severity: `critical`
- Reproduction (as reported): Download a symlinked file via SSH browser or SFTP.
- Expected: Full target content (or explicit symlink) with verified size.
- Actual: File sometimes truncated, apparently without error.
- Possible root cause: Size taken from lstat of link rather than target (inferred).
- Known workaround: Upgrade; download the target path.
- MyTerm prevention: Stat the resolved target; verify bytes received == size; never report success on short read.
- Regression test: REG-003 (File corruption); test status: not implemented

### MOBA-013

**ASCII-mode SFTP downloads could corrupt files**

- Source(s): [Mobatek release notes v10.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2017-02-18
- Affected version: < 10.0
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Download in ASCII mode from some Unix servers.
- Expected: Byte-identical file (or explicit, reversible line-ending conversion).
- Actual: Possible file corruption.
- Possible root cause: Line-ending conversion bug.
- Known workaround: Use binary mode.
- MyTerm prevention: Binary-only transfers by default; any conversion opt-in and checksummed.
- Regression test: REG-003 (File corruption); test status: not implemented

### MOBA-014

**SCP browser mishandled files larger than 4 GB**

- Source(s): [Mobatek release notes v21.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2021-03-06
- Affected version: < 21.0
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Transfer a >4 GB file in SCP browser mode.
- Expected: Correct size and content.
- Actual: Wrong handling of size > 4 GB.
- Possible root cause: 32-bit size field.
- Known workaround: Use SFTP mode.
- MyTerm prevention: u64 sizes everywhere; >4 GiB fixtures in CI.
- Regression test: REG-045 (Transfer metadata fidelity); test status: not implemented

### MOBA-015

**File permissions lost when 'Preserve file dates' was checked**

- Source(s): [Mobatek release notes v22.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2022-06-26
- Affected version: < 22.1
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Enable preserve dates; upload/download via SSH browser.
- Expected: Dates and permissions both preserved.
- Actual: Permissions lost.
- Possible root cause: Attribute-setting call overwrote mode.
- Known workaround: Upgrade.
- MyTerm prevention: Set attributes with explicit field masks; fixture checks mode+mtime.
- Regression test: REG-045 (Transfer metadata fidelity); test status: not implemented

### MOBA-016

**Multi-file upload stuck when preserve-dates enabled**

- Source(s): [Mobatek release notes v11.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2018-11-01
- Affected version: < 11.0
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Upload several files with preserve dates on.
- Expected: All files upload.
- Actual: Upload got stuck.
- Possible root cause: Unknown (attribute step blocked queue).
- Known workaround: Disable preserve dates.
- MyTerm prevention: Per-file attribute failure is reported, never blocks the queue.
- Regression test: REG-045 (Transfer metadata fidelity); test status: not implemented

### MOBA-017

**Wrong file dates (wrong year, leap day) and errors for long paths**

- Source(s): [Mobatek release notes v10.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v20.2](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2017-02-18
- Affected version: < 10.0; < 20.2
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): List files with older dates, on Feb 29, or with paths > 128 chars.
- Expected: Correct dates; any path length.
- Actual: Wrong year shown; leap-day bug; error for paths over 128 characters.
- Possible root cause: Ad-hoc date parsing of ls output; fixed buffers.
- Known workaround: Upgrade.
- MyTerm prevention: Use SFTP attrs (not ls parsing); property tests for dates; no fixed path buffers.
- Regression test: REG-045 (Transfer metadata fidelity); test status: not implemented

### MOBA-018

**Empty directories not downloaded via SFTP browser**

- Source(s): [Mobatek release notes v6.6](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2013-11-11
- Affected version: < 6.6
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Download a tree containing empty directories.
- Expected: Empty directories recreated.
- Actual: They were skipped.
- Possible root cause: Recursive walker only created dirs for files.
- Known workaround: Upgrade.
- MyTerm prevention: Tree fixtures include empty dirs.
- Regression test: REG-045 (Transfer metadata fidelity); test status: not implemented

### MOBA-019

**Freeze on unusual paths such as /usr//../**

- Source(s): [Mobatek release notes v9.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2016-07-01
- Affected version: < 9.1
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Run ls -al /usr//../ (with path following active).
- Expected: Normal output.
- Actual: Freeze.
- Possible root cause: Path normalisation loop.
- Known workaround: Upgrade.
- MyTerm prevention: Fuzzed path normalisation with termination guarantees.
- Regression test: REG-016 (Path handling); test status: not implemented

### MOBA-020

**SCP folder upload over an existing same-name folder**

- Source(s): [Mobatek release notes v10.6](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2018-05-27
- Affected version: < 10.6
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Upload folder X where remote X exists.
- Expected: Documented merge with per-file conflict policy.
- Actual: Incorrect behaviour (vendor changed to merge contents).
- Possible root cause: Undefined overwrite semantics.
- Known workaround: Upgrade.
- MyTerm prevention: Explicit conflict policy (ask/skip/overwrite/rename) per transfer.
- Regression test: REG-016 (Path handling); test status: not implemented

### MOBA-021

**SFTP panel struggles with large uploads (review complaint)**

- Source(s): [Capterra/G2 MobaXterm review summaries (via search index)](https://www.capterra.com/p/209929/MobaXTerm/reviews/)
- Report date: unknown (not visible to us)
- Affected version: unknown
- Verification: `unverified`; Severity: `medium`
- Reproduction (as reported): Upload large files through the terminal's SFTP panel.
- Expected: Steady throughput, resumable, UI responsive.
- Actual: Reviewer says the panel sometimes struggles with large files.
- Possible root cause: Unknown.
- Known workaround: Use a dedicated SFTP client.
- MyTerm prevention: Pipelined SFTP with bounded buffers; resume; throughput benchmark in CI.
- Regression test: REG-002 (Slow SFTP blocks UI); test status: not implemented

### MOBA-022

**Download problems reported with 23.6; site recommends 23.5**

- Source(s): [NeSI support FAQ](https://docs.nesi.org.nz/General/FAQs/Why_cant_I_log_in_using_MobaXTerm); [Alliance Canada MFA docs](https://docs.alliancecan.ca/wiki/Multifactor_authentication)
- Report date: unknown (not visible to us)
- Affected version: 23.6
- Verification: `unverified`; Severity: `medium`
- Reproduction (as reported): Download files via MobaXterm 23.6 to an MFA-protected cluster.
- Expected: Downloads complete.
- Actual: Some users reported download issues; HPC sites recommend 23.5.
- Possible root cause: Unknown regression.
- Known workaround: Use 23.5.
- MyTerm prevention: Transfer regression suite against MFA test server in CI.
- Regression test: REG-003 (File corruption); test status: not implemented

### MOBA-023

**SSH browser followed the wrong terminal when the same session was open twice**

- Source(s): [Mobatek release notes v11.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2018-11-01
- Affected version: < 11.0
- Verification: `historical_fixed`; Severity: `critical`
- Reproduction (as reported): Open the same saved session twice; cd in the second; use the browser.
- Expected: Browser tied to its own tab's connection.
- Actual: Browser followed the other terminal.
- Possible root cause: Follower keyed by session name, not connection.
- Known workaround: Upgrade.
- MyTerm prevention: Browser bound to connection ID + host + identity; shown in identity strip.
- Regression test: REG-026 (File browser identity binding); test status: not implemented

### MOBA-024

**SCP browser 'Follow terminal' followed only the first of two identical sessions**

- Source(s): [Mobatek release notes v20.4](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2020-10-25
- Affected version: < 20.4
- Verification: `historical_fixed`; Severity: `critical`
- Reproduction (as reported): Two identical SSH sessions, SCP browser mode, follow terminal on.
- Expected: Each browser follows its own tab.
- Actual: Only the first session was followed.
- Possible root cause: Same class as previous entry (regression).
- Known workaround: Upgrade.
- MyTerm prevention: Same as above; regression test with duplicate sessions.
- Regression test: REG-026 (File browser identity binding); test status: not implemented

### MOBA-025

**After nested ssh (A to B) the file browser stays on host A**

- Source(s): [Super User q1804247 (via search index; page not fetched)](https://superuser.com/questions/1804247/mobaxterm-file-browser-not-following-terminal-after-multiple-ssh-hops); [MobaXterm documentation: Follow SSH path is experimental](https://mobaxterm.mobatek.net/documentation.html)
- Report date: unknown (not visible to us)
- Affected version: unknown
- Verification: `confirmed`; Severity: `critical`
- Reproduction (as reported): SSH to A, then run ssh B inside the terminal; look at the side browser.
- Expected: UI makes clear the browser is on A (or offers a jump-host browser to B); never implies B.
- Actual: Browser stays at A's path and resumes syncing after leaving B; answer suggests configuring A as a jump host.
- Possible root cause: Browser is a separate connection to A; terminal prompt changes are not a reliable host signal.
- Known workaround: Configure A as jump host for B.
- MyTerm prevention: Never infer host from prompt text; browser labelled with its bound host; uploads blocked if the user targets a different host.
- Regression test: REG-026 (File browser identity binding); test status: not implemented

### MOBA-026

**Follow terminal broken by login-script output (byobu)**

- Source(s): [Stack Overflow q41830936 (via search index; page not fetched)](https://stackoverflow.com/questions/41830936/mobaxterm-follow-terminal-folder-stfp-and-byobu)
- Report date: unknown (not visible to us)
- Affected version: unknown
- Verification: `unverified`; Severity: `medium`
- Reproduction (as reported): Remote login script prints output (byobu); enable follow terminal.
- Expected: Follow works or is explicitly unavailable.
- Actual: SFTP/follow broke until output was redirected to /dev/null.
- Possible root cause: Follow relies on parsing or injecting into shell output.
- Known workaround: Redirect login-script output.
- MyTerm prevention: No command injection into the user's shell; cwd tracking only via OSC 7 or explicit opt-in shell integration.
- Regression test: REG-026 (File browser identity binding); test status: not implemented

### MOBA-027

**SSH browser empty after quick tab switching with Follow terminal**

- Source(s): [Mobatek release notes v26.4](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v26.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2026-06-11
- Affected version: < 26.4
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Enable follow terminal; switch tabs quickly, or let listing and follow run together.
- Expected: Browser shows the current tab's listing.
- Actual: Browser sometimes empty.
- Possible root cause: Stale async responses applied to the wrong view.
- Known workaround: Upgrade; run cd . to refresh.
- MyTerm prevention: Responses tagged with session+request generation; stale ones dropped.
- Regression test: REG-004 (Rapid tab switching); test status: not implemented

### MOBA-028

**Follow terminal folder issues with remote monitoring enabled**

- Source(s): [Mobatek release notes v10.9](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2018-08-02
- Affected version: < 10.9
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Enable remote monitoring and follow terminal folder.
- Expected: Both work.
- Actual: Follow misbehaved.
- Possible root cause: Shared command channel interference (inferred).
- Known workaround: Disable monitoring.
- MyTerm prevention: Monitoring uses its own channel; no shared parsing state.
- Regression test: REG-004 (Rapid tab switching); test status: not implemented

### MOBA-029

**Follow SSH path is experimental; view goes stale after switching tabs**

- Source(s): [MobaXterm documentation](https://mobaxterm.mobatek.net/documentation.html)
- Report date: unknown (not visible to us)
- Affected version: current docs
- Verification: `confirmed`; Severity: `medium`
- Reproduction (as reported): Switch away and back to a tab with folder view.
- Expected: View is current.
- Actual: Vendor documents that view may not update; workaround is running cd . .
- Possible root cause: Design limitation.
- Known workaround: Run cd . .
- MyTerm prevention: Generation-tagged state; refresh on focus without user action.
- Regression test: REG-004 (Rapid tab switching); test status: not implemented

### MOBA-030

**SFTP side browser opens a second connection, forcing a second MFA prompt**

- Source(s): [Alliance Canada MFA docs](https://docs.alliancecan.ca/wiki/Multifactor_authentication); [University of Hawaii MobaXterm guide](https://uhawaii.atlassian.net/wiki/x/MwArKw)
- Report date: unknown (not visible to us)
- Affected version: all with SFTP browser
- Verification: `confirmed`; Severity: `high`
- Reproduction (as reported): Connect to an MFA-protected host with default settings.
- Expected: One MFA approval per connection.
- Actual: Terminal and file browser each authenticate; second MFA push/prompt required.
- Possible root cause: Browser uses a separate SSH connection.
- Known workaround: Switch SSH-browser type to SCP or None; uncheck SFTP browser.
- MyTerm prevention: One transport per session; SFTP as a channel on it; auth broker prompts once.
- Regression test: REG-008 (Duplicate authentication); test status: not implemented

### MOBA-031

**Sidebar folder navigation and transfers trigger further MFA requests**

- Source(s): [Alliance Canada MFA docs](https://docs.alliancecan.ca/wiki/Multifactor_authentication)
- Report date: unknown (not visible to us)
- Affected version: 23.6 onward (per site)
- Verification: `confirmed`; Severity: `high`
- Reproduction (as reported): Navigate folders or transfer files in the left pane on an MFA cluster.
- Expected: No extra prompts after login.
- Actual: Up to three authenticated connections (terminal, listing, transfer); each folder change can start another MFA request.
- Possible root cause: Per-operation connections.
- Known workaround: Use version 23.5 / SCP mode per site guidance.
- MyTerm prevention: Connection reuse; regression test counts auth prompts per session.
- Regression test: REG-008 (Duplicate authentication); test status: not implemented

### MOBA-032

**Hidden MFA (Duo) windows behind other windows cause indefinite hangs**

- Source(s): [Alliance Canada MFA docs](https://docs.alliancecan.ca/wiki/Multifactor_authentication)
- Report date: unknown (not visible to us)
- Affected version: unknown
- Verification: `confirmed`; Severity: `high`
- Reproduction (as reported): Trigger file-pane operations on an MFA host while other windows are on top.
- Expected: Prompt visible in the pane that needs it.
- Actual: Operations hang; prompts may be waiting behind other windows.
- Possible root cause: Auth prompts are separate top-level windows.
- Known workaround: Look for hidden prompt windows.
- MyTerm prevention: In-pane prompts owned by the connection; never a hidden modal.
- Regression test: REG-043 (Authentication prompt visibility); test status: not implemented

### MOBA-033

**SSH key passphrase requested twice (64-bit mode)**

- Source(s): [Mobatek release notes v23.2](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2023-06-25
- Affected version: < 23.2
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Connect with an encrypted key in 64-bit build.
- Expected: Passphrase asked once.
- Actual: Asked twice.
- Possible root cause: Two consumers of the key without shared unlock.
- Known workaround: Upgrade.
- MyTerm prevention: Single auth broker caches unlocked key for the connection attempt.
- Regression test: REG-008 (Duplicate authentication); test status: not implemented

### MOBA-034

**Tunnel proxy password requested twice, or when no auth needed**

- Source(s): [Mobatek release notes v22.1](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v22.2](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2022-06-26
- Affected version: < 22.2
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Configure a tunnel through a proxy with/without auth.
- Expected: Prompt once only if required.
- Actual: Password decrypted incorrectly and asked twice; prompt shown with no auth required.
- Possible root cause: Credential decode/dispatch bugs.
- Known workaround: Upgrade.
- MyTerm prevention: Auth broker test matrix incl. proxies.
- Regression test: REG-008 (Duplicate authentication); test status: not implemented

### MOBA-035

**Overlapping password and save-password prompts**

- Source(s): [Mobatek release notes v25.3](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2025-10-03
- Affected version: < 25.3
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): SSH to FreeBSD with password auth.
- Expected: Sequential, clear prompts.
- Actual: Prompts overlapped.
- Possible root cause: Concurrent modal windows.
- Known workaround: Upgrade.
- MyTerm prevention: One prompt at a time per connection, in-pane.
- Regression test: REG-043 (Authentication prompt visibility); test status: not implemented

### MOBA-036

**MultiExec freeze with keyboard-interactive auth on several sessions to one host**

- Source(s): [Mobatek release notes v9.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2016-05-04
- Affected version: < 9.0
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Open several sessions to one host using keyboard-interactive auth; enable MultiExec.
- Expected: Each prompt handled per session.
- Actual: Freeze.
- Possible root cause: Broadcast input fed into blocking prompts.
- Known workaround: Upgrade.
- MyTerm prevention: Broadcast never targets panes in auth state; prompts are per connection.
- Regression test: REG-043 (Authentication prompt visibility); test status: not implemented

### MOBA-037

**Dialogs hidden behind main window or fullscreen RDP**

- Source(s): [Mobatek release notes v21.5](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v7.2](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v20.4](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2021-11-25
- Affected version: < 21.5
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Trigger save-password with fullscreen RDP; open new-folder/rename or SSH-key dialogs.
- Expected: Dialog visible and focused.
- Actual: Dialog behind fullscreen RDP or main window.
- Possible root cause: Z-order/owner window bugs.
- Known workaround: Upgrade; Alt+Tab.
- MyTerm prevention: In-pane prompts; no unowned modals.
- Regression test: REG-043 (Authentication prompt visibility); test status: not implemented

### MOBA-038

**Login prompt characters unmasked when MobaXterm was hidden**

- Source(s): [Mobatek release notes v23.2](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2023-06-25
- Affected version: < 23.2
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Hide MobaXterm and launch an SSH session without stored login.
- Expected: Input masked.
- Actual: Characters shown unmasked.
- Possible root cause: Masking tied to visible window state.
- Known workaround: Upgrade.
- MyTerm prevention: Masking is a property of the prompt, independent of window state.
- Regression test: REG-029 (Secret input masking); test status: not implemented

### MOBA-039

**Cancelled SFTP auth sent a password anyway (CVE-2022-38337); Cancel did not abort**

- Source(s): [Mobatek release notes v22.2](https://mobaxterm.mobatek.net/download-home-edition.html); [NVD CVE-2022-38337](https://nvd.nist.gov/vuln/detail/CVE-2022-38337)
- Report date: 2022-11-15
- Affected version: < 22.2
- Verification: `historical_fixed`; Severity: `critical`
- Reproduction (as reported): Cancel an SFTP authentication prompt.
- Expected: Connection aborted; nothing sent.
- Actual: A hardcoded/canceled password was sent to the server; cancel did not abort correctly.
- Possible root cause: Fallthrough on cancel path.
- Known workaround: Upgrade.
- MyTerm prevention: Cancel is a typed outcome that closes the transport; test asserts no auth packet after cancel.
- Regression test: REG-028 (Authentication cancel safety); test status: not implemented

### MOBA-040

**SSH browser switched to SCP during keyboard-interactive login without 2FA**

- Source(s): [Mobatek release notes v12.4](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2019-12-01
- Affected version: < 12.4
- Verification: `historical_fixed`; Severity: `low`
- Reproduction (as reported): Keyboard-interactive login without 2FA.
- Expected: Configured browser mode kept.
- Actual: Switched to SCP.
- Possible root cause: Heuristic MFA detection.
- Known workaround: Upgrade.
- MyTerm prevention: No heuristics on auth method; reuse the transport.
- Regression test: REG-008 (Duplicate authentication); test status: not implemented

### MOBA-041

**SFTP authentication issues after many SSH keys used**

- Source(s): [Mobatek release notes v22.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2022-06-26
- Affected version: < 22.1
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Use many different keys over time; open SFTP.
- Expected: Correct key offered.
- Actual: SFTP auth issues.
- Possible root cause: Offering too many identities (MaxAuthTries).
- Known workaround: Upgrade.
- MyTerm prevention: Offer only configured identity first; IdentitiesOnly-like behaviour; clear 'too many auth failures' diagnostics.
- Regression test: REG-007 (SSH agent recovery); test status: not implemented

### MOBA-042

**SFTP browser in parallel with SSH fails through a PAM bastion**

- Source(s): [BeyondTrust community thread (via search index)](https://beekeepers.beyondtrust.com/general-40/ssh-using-secure-crt-winscp-or-sftp-clients-6755)
- Report date: unknown (not visible to us)
- Affected version: unknown
- Verification: `unverified`; Severity: `high`
- Reproduction (as reported): Connect through a privileged-access bastion; open the SCP/SFTP browser alongside SSH.
- Expected: Both work over one approved session.
- Actual: Terminal works; parallel browser does not (user experience).
- Possible root cause: Bastion allows one session per approval; client opens a second.
- Known workaround: Use a separate transfer tool.
- MyTerm prevention: Reuse one transport; bastion profile disables extra connections.
- Regression test: REG-008 (Duplicate authentication); test status: not implemented

### MOBA-043

**SSH agent failed with keys larger than 2048 bits**

- Source(s): [Mobatek release notes v12.2](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2019-09-17
- Affected version: < 12.2
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Use a 4096-bit RSA key via agent from command-line SSH.
- Expected: Works.
- Actual: Agent failure.
- Possible root cause: Buffer/size limit in agent protocol code.
- Known workaround: Upgrade.
- MyTerm prevention: Agent tests with 4096/8192-bit RSA, ed25519, ECDSA, FIDO.
- Regression test: REG-007 (SSH agent recovery); test status: not implemented

### MOBA-044

**MobAgent/PuTTY agent 64-bit OpenSSH key requests broken**

- Source(s): [Mobatek release notes v26.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2026-03-06
- Affected version: < 26.1
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Request keys from MobAgent with 64-bit OpenSSH.
- Expected: Keys listed.
- Actual: Requests failed.
- Possible root cause: Agent protocol interop bug.
- Known workaround: Upgrade.
- MyTerm prevention: Agent interop tests against OpenSSH ssh-add/ssh.
- Regression test: REG-007 (SSH agent recovery); test status: not implemented

### MOBA-045

**Pageant keys used although Pageant/MobAgent disabled**

- Source(s): [Mobatek release notes v21.1](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v25.4](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2021-04-20
- Affected version: < 21.1; < 25.4
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Disable MobAgent and Pageant (or uncheck external PuTTY agent); connect.
- Expected: No agent queried.
- Actual: Keys requested from Pageant anyway (bug recurred in 25.4).
- Possible root cause: Agent probe ignored settings.
- Known workaround: Upgrade.
- MyTerm prevention: Agent use gated by explicit setting; test asserts no agent socket/pipe opened.
- Regression test: REG-030 (Agent and key-source consent); test status: not implemented

### MOBA-046

**SSH agent forwarding stayed enabled after being unchecked**

- Source(s): [Mobatek release notes v8.3](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2015-10-31
- Affected version: < 8.3
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Uncheck agent forwarding; connect.
- Expected: No forwarding.
- Actual: Forwarding still active.
- Possible root cause: Stale setting propagation.
- Known workaround: Upgrade.
- MyTerm prevention: Forwarding off by default; per-session; test on server side for SSH_AUTH_SOCK.
- Regression test: REG-030 (Agent and key-source consent); test status: not implemented

### MOBA-047

**ssh-agent/ssh-pageant did not restart after MobaXterm was killed**

- Source(s): [Mobatek release notes v6.6](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2013-11-11
- Affected version: < 6.6
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Kill MobaXterm; restart.
- Expected: Agent available.
- Actual: Agent not restarted.
- Possible root cause: Stale pid/socket files.
- Known workaround: Upgrade.
- MyTerm prevention: Agent socket ownership checks and stale cleanup on start.
- Regression test: REG-007 (SSH agent recovery); test status: not implemented

### MOBA-048

**Embedded agent Close button quit the agent instead of hiding it**

- Source(s): [Mobatek release notes v20.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2020-02-15
- Affected version: < 20.0
- Verification: `historical_fixed`; Severity: `low`
- Reproduction (as reported): Open agent window; click Close.
- Expected: Window hides.
- Actual: Agent process quit.
- Possible root cause: UI wiring.
- Known workaround: Upgrade.
- MyTerm prevention: Agent lifecycle separate from its UI.
- Regression test: REG-007 (SSH agent recovery); test status: not implemented

### MOBA-049

**SCP-mode SSH session using agent closed right after authentication**

- Source(s): [Mobatek release notes v9.3](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2016-09-19
- Affected version: 9.2
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): SCP browser mode + agent auth.
- Expected: Session stays.
- Actual: Session closed after auth.
- Possible root cause: Regression in 9.2.
- Known workaround: Upgrade.
- MyTerm prevention: Agent + browser combination in matrix tests.
- Regression test: REG-007 (SSH agent recovery); test status: not implemented

### MOBA-050

**No remote host-key check for SFTP connections (CVE-2022-38336)**

- Source(s): [Mobatek release notes v22.2](https://mobaxterm.mobatek.net/download-home-edition.html); [NVD CVE-2022-38336](https://nvd.nist.gov/vuln/detail/CVE-2022-38336)
- Report date: 2022-11-15
- Affected version: < 22.2 (NVD: < 22.1)
- Verification: `historical_fixed`; Severity: `critical`
- Reproduction (as reported): MITM the SFTP connection with a different host key.
- Expected: Connection refused with host-key warning.
- Actual: SFTP connected without verifying the host key.
- Possible root cause: Auxiliary connection bypassed verification.
- Known workaround: Upgrade.
- MyTerm prevention: One host-key verifier shared by every connection type; MITM test for each.
- Regression test: REG-027 (Host-key verification on every connection); test status: not implemented

### MOBA-051

**Host keys taken from PuTTY store, conflicting with MobaXterm's own**

- Source(s): [Mobatek release notes v9.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2016-07-01
- Affected version: < 9.1
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Edit a host key in MobaXterm while PuTTY has another.
- Expected: One authoritative store.
- Actual: Mismatched keys used.
- Possible root cause: Multiple stores.
- Known workaround: Upgrade.
- MyTerm prevention: Single known-hosts store; imports are explicit and reviewed.
- Regression test: REG-027 (Host-key verification on every connection); test status: not implemented

### MOBA-052

**ECDSA P-521 signatures used biased deterministic nonces (CVE-2024-31497)**

- Source(s): [Mobatek release notes v24.1](https://mobaxterm.mobatek.net/download-home-edition.html); [NVD CVE-2024-31497](https://nvd.nist.gov/vuln/detail/CVE-2024-31497)
- Report date: 2024-04-26
- Affected version: < 24.1
- Verification: `historical_fixed`; Severity: `critical`
- Reproduction (as reported): Sign with a P-521 key (e.g. via agent).
- Expected: Unbiased nonces.
- Actual: Biased nonce allows private-key recovery from ~60 signatures (PuTTY-derived code).
- Possible root cause: Inherited PuTTY nonce generation.
- Known workaround: Upgrade and rotate P-521 keys.
- MyTerm prevention: Use vetted crypto crates only; KAT + statistical nonce tests.
- Regression test: REG-031 (Crypto correctness known-answer tests); test status: not implemented

### MOBA-053

**RSA SHA-2 signature zero-padding bug**

- Source(s): [Mobatek release notes v25.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2025-01-18
- Affected version: < 25.0
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Sign with rsa-sha2-256/512 when the signature has leading zeros.
- Expected: Valid signature.
- Actual: Padding wrong, occasional auth failures.
- Possible root cause: Incorrect length handling.
- Known workaround: Upgrade.
- MyTerm prevention: KAT vectors with leading-zero signatures.
- Regression test: REG-031 (Crypto correctness known-answer tests); test status: not implemented

### MOBA-054

**SSH failures caused by hardware-accelerated encryption**

- Source(s): [Mobatek release notes v12.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2019-08-05
- Affected version: < 12.1
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Connect on CPUs with AES acceleration.
- Expected: Works.
- Actual: Connection failures.
- Possible root cause: Accelerated path bug.
- Known workaround: Upgrade.
- MyTerm prevention: CI runs crypto tests with acceleration forced on and off.
- Regression test: REG-031 (Crypto correctness known-answer tests); test status: not implemented

### MOBA-055

**SSH keys and passphrases readable from process memory (CVE-2019-7690)**

- Source(s): [Mobatek release notes v12.0](https://mobaxterm.mobatek.net/download-home-edition.html); [NVD CVE-2019-7690](https://nvd.nist.gov/vuln/detail/CVE-2019-7690)
- Report date: 2019-07-28
- Affected version: 11.1
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Connect with a key, disconnect; dump process memory.
- Expected: No key material retained.
- Actual: Keys/passphrases remained in memory.
- Possible root cause: No zeroization.
- Known workaround: Upgrade.
- MyTerm prevention: zeroize on drop for all secret types; memory-scan test.
- Regression test: REG-032 (Secret hygiene in memory and at rest); test status: not implemented

### MOBA-056

**Saved passwords encrypted with all-zero IV (CVE-2025-0714)**

- Source(s): [Mobatek release notes v25.0](https://mobaxterm.mobatek.net/download-home-edition.html); [NVD CVE-2025-0714](https://nvd.nist.gov/vuln/detail/CVE-2025-0714); [cirosec advisory](https://cirosec.de/en/news/2025/02/page/2)
- Report date: 2025-01-18
- Affected version: < 25.0
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Store the same password for two sessions; compare ciphertexts.
- Expected: Different ciphertexts.
- Actual: Identical ciphertext reveals reuse.
- Possible root cause: Static IV.
- Known workaround: Upgrade and re-save passwords.
- MyTerm prevention: No app-level encryption; OS keychain only.
- Regression test: REG-032 (Secret hygiene in memory and at rest); test status: not implemented

### MOBA-057

**Stored credentials extractable by public tooling**

- Source(s): [XM Cyber research](https://www.xmcyber.com/blog/extracting-encrypted-credentials-from-common-tools-2/); [Rapid7 Metasploit module](https://www.rapid7.com/db/modules/post/windows/gather/credentials/moba_xterm)
- Report date: unknown (not visible to us)
- Affected version: all
- Verification: `confirmed`; Severity: `high`
- Reproduction (as reported): Gain user-level access to a workstation with saved MobaXterm credentials.
- Expected: Secrets protected by OS keychain policy.
- Actual: Credentials in registry/ini; public module dumps and attempts to decrypt them.
- Possible root cause: App-managed reversible storage.
- Known workaround: Use master password; prefer keys.
- MyTerm prevention: Keychain only; never write secrets to config or exports.
- Regression test: REG-032 (Secret hygiene in memory and at rest); test status: not implemented

### MOBA-058

**mobaxterm: URI handler argument injection (CVE-2019-13475)**

- Source(s): [Mobatek release notes v12.0](https://mobaxterm.mobatek.net/download-home-edition.html); [NVD CVE-2019-13475](https://nvd.nist.gov/vuln/detail/CVE-2019-13475)
- Report date: 2019-07-28
- Affected version: 11.1
- Verification: `historical_fixed`; Severity: `critical`
- Reproduction (as reported): Visit a crafted mobaxterm: URL.
- Expected: Refused or opens a validated session only.
- Actual: Arbitrary command execution.
- Possible root cause: Unsanitised argument passing.
- Known workaround: Upgrade.
- MyTerm prevention: Typed URI parser; allow-list; structured args.
- Regression test: REG-033 (URI handler and launch-argument injection); test status: not implemented

### MOBA-059

**Protocol handler command injection (CVE-2019-16305)**

- Source(s): [Mobatek release notes v12.3](https://mobaxterm.mobatek.net/download-home-edition.html); [NVD CVE-2019-16305](https://nvd.nist.gov/vuln/detail/CVE-2019-16305)
- Report date: 2019-10-08
- Affected version: 11.1, 12.1
- Verification: `historical_fixed`; Severity: `critical`
- Reproduction (as reported): Craft URL not mapping to an existing session.
- Expected: Refused.
- Actual: Command injection.
- Possible root cause: Same class.
- Known workaround: Upgrade.
- MyTerm prevention: Only open URIs referencing existing saved sessions or validated host strings.
- Regression test: REG-033 (URI handler and launch-argument injection); test status: not implemented

### MOBA-060

**Buffer overflow in session file username field (CVE-2019-25741)**

- Source(s): [NVD CVE-2019-25741](https://nvd.nist.gov/vuln/detail/CVE-2019-25741)
- Report date: unknown (not visible to us)
- Affected version: 12.1 (fix version not established)
- Verification: `confirmed`; Severity: `critical`
- Reproduction (as reported): Import/open a session file with an oversized username.
- Expected: Rejected.
- Actual: Buffer overflow, possible code execution.
- Possible root cause: Fixed-size buffer.
- Known workaround: Upgrade; don't open untrusted session files.
- MyTerm prevention: Memory-safe parser; fuzz import formats.
- Regression test: REG-025 (Untrusted import files); test status: not implemented

### MOBA-061

**Rapid tab-title changes hang the GUI (CVE-2021-28847)**

- Source(s): [NVD CVE-2021-28847](https://nvd.nist.gov/vuln/detail/CVE-2021-28847)
- Report date: unknown (not visible to us)
- Affected version: < 21.0
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Server floods OSC title-change sequences.
- Expected: Titles coalesced; UI responsive.
- Actual: Windows GUI hangs.
- Possible root cause: One SetWindowText per sequence.
- Known workaround: Upgrade.
- MyTerm prevention: Coalesce/rate-limit title updates per frame.
- Regression test: REG-014 (Malicious terminal sequences); test status: not implemented

### MOBA-062

**MoTTY terminal emulator flaw (CVE-2015-5309)**

- Source(s): [Mobatek release notes v8.4](https://mobaxterm.mobatek.net/download-home-edition.html); [NVD CVE-2015-5309](https://nvd.nist.gov/vuln/detail/CVE-2015-5309)
- Report date: 2015-11-20
- Affected version: < 8.4
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Server sends a crafted escape sequence (PuTTY ECH integer overflow class).
- Expected: Ignored safely.
- Actual: Memory corruption risk.
- Possible root cause: Inherited PuTTY terminal code.
- Known workaround: Upgrade.
- MyTerm prevention: Fuzz VT parser; bounds-checked grid ops.
- Regression test: REG-014 (Malicious terminal sequences); test status: not implemented

### MOBA-063

**Embedded X11 server accepted connections without access control (CVE-2015-7244)**

- Source(s): [Mobatek release notes v8.3](https://mobaxterm.mobatek.net/download-home-edition.html); [NVD CVE-2015-7244](https://nvd.nist.gov/vuln/detail/CVE-2015-7244)
- Report date: 2015-10-31
- Affected version: < 8.3
- Verification: `historical_fixed`; Severity: `critical`
- Reproduction (as reported): Remote host connects to the local X server.
- Expected: Refused unless authorised.
- Actual: Remote command execution possible.
- Possible root cause: Access control off by default.
- Known workaround: Upgrade.
- MyTerm prevention: Loopback-only, cookie-authenticated, off by default.
- Regression test: REG-034 (Embedded listeners secure by default); test status: not implemented

### MOBA-064

**Embedded Telnet server without authentication (CVE-2017-15376)**

- Source(s): [NVD CVE-2017-15376](https://nvd.nist.gov/vuln/detail/CVE-2017-15376)
- Report date: unknown (not visible to us)
- Affected version: 10.4 (fix version not established)
- Verification: `confirmed`; Severity: `critical`
- Reproduction (as reported): Start the Telnet server; connect from another machine.
- Expected: Login required.
- Actual: Commands run without login (per CVE record).
- Possible root cause: Insecure default.
- Known workaround: Don't run the server.
- MyTerm prevention: Don't ship unauthenticated servers; if any, loopback + auth.
- Regression test: REG-034 (Embedded listeners secure by default); test status: not implemented

### MOBA-065

**TFTP/FTP servers allowed files outside their root (CVE-2017-6805)**

- Source(s): [Mobatek release notes v10.2](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v10.4](https://mobaxterm.mobatek.net/download-home-edition.html); [NVD CVE-2017-6805](https://nvd.nist.gov/vuln/detail/CVE-2017-6805)
- Report date: 2017-03-20
- Affected version: < 10.2 (TFTP); < 10.4 (FTP)
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Request ../../ paths from the embedded server.
- Expected: Denied.
- Actual: Files outside root retrieved.
- Possible root cause: No path jail.
- Known workaround: Upgrade.
- MyTerm prevention: Canonicalise and jail; traversal fuzz tests.
- Regression test: REG-034 (Embedded listeners secure by default); test status: not implemented

### MOBA-066

**SSH gateway forwards bound to all adapters instead of loopback**

- Source(s): [Mobatek release notes v8.5](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2015-12-19
- Affected version: < 8.5
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Use an SSH gateway; scan from the LAN.
- Expected: Forward listens on loopback only.
- Actual: Bound on any adapter.
- Possible root cause: Default bind address.
- Known workaround: Upgrade.
- MyTerm prevention: Loopback default; explicit opt-in for others with warning.
- Regression test: REG-034 (Embedded listeners secure by default); test status: not implemented

### MOBA-067

**Library search-path / unused DLL loading vulnerabilities**

- Source(s): [Mobatek release notes v26.1](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v26.2](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v26.4](https://mobaxterm.mobatek.net/download-home-edition.html); [NVD CVE-2026-25866](https://nvd.nist.gov/vuln/detail/CVE-2026-25866)
- Report date: 2026-03-06
- Affected version: < 26.4
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Place a malicious DLL in a searched directory.
- Expected: Not loaded.
- Actual: Loaded (CVE-2026-25866, CVE-2026-6421, CVE-2026-11879, CVE-2026-11967 per vendor notes).
- Possible root cause: Unsafe DLL search order.
- Known workaround: Upgrade.
- MyTerm prevention: SetDefaultDllDirectories, signed binaries, no CWD loading.
- Regression test: REG-035 (Windows library loading and installer hardening); test status: not implemented

### MOBA-068

**MSI uninstall action local privilege escalation (CVE-2024-48200)**

- Source(s): [Mobatek release notes v24.3](https://mobaxterm.mobatek.net/download-home-edition.html); [NVD CVE-2024-48200](https://nvd.nist.gov/vuln/detail/CVE-2024-48200)
- Report date: 2024-10-30
- Affected version: 24.2
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Trigger MSI repair/uninstall as low-privileged user.
- Expected: No elevation.
- Actual: Console popup abuse for LPE.
- Possible root cause: Custom action spawning a console.
- Known workaround: Upgrade.
- MyTerm prevention: No interactive custom actions in installer.
- Regression test: REG-035 (Windows library loading and installer hardening); test status: not implemented

### MOBA-069

**Bundled component vulnerabilities (OpenSSL, bash, OpenSSH, curl)**

- Source(s): [Mobatek release notes v7.1](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v7.3](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v8.6](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v23.4](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2014-04-12
- Affected version: various
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Use versions bundling vulnerable libraries.
- Expected: Deps patched promptly.
- Actual: Shipped Heartbleed-era OpenSSL, Shellshock bash, OpenSSH CVE-2016-0777/0778, curl CVE-2023-38545 until updated.
- Possible root cause: Large bundled Cygwin/userland.
- Known workaround: Upgrade.
- MyTerm prevention: Minimal bundle; cargo audit/deny gate; SBOM.
- Regression test: REG-056 (Dependency vulnerability gate); test status: not implemented

### MOBA-070

**Remote monitoring crashed on long server messages; df output misparsed**

- Source(s): [Mobatek release notes v20.2](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v11.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2020-04-10
- Affected version: < 20.2
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Remote monitoring on a server with long messages or wrapped df output.
- Expected: Robust parsing.
- Actual: Crash / wrong values.
- Possible root cause: Parsing untrusted text output.
- Known workaround: Disable monitoring.
- MyTerm prevention: Treat remote output as untrusted; fuzz parsers; bounded fields.
- Regression test: REG-014 (Malicious terminal sequences); test status: not implemented

### MOBA-071

**Legacy SSH handling bugs (ssh-rsa host key, wrong legacy message, dh-group14 assertion)**

- Source(s): [Mobatek release notes v26.5](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v25.1](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v8.5](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2026-09-11
- Affected version: < 26.5
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Connect with ssh -legacy to a server offering ssh-rsa host key; connect to server with only old algorithms.
- Expected: Explicit legacy mode connects; accurate message.
- Actual: Legacy mode failed; incorrect message; assertion with dh-group14-sha1.
- Possible root cause: Algorithm negotiation edge cases.
- Known workaround: Upgrade.
- MyTerm prevention: Legacy-server Docker matrix in CI.
- Regression test: REG-039 (Legacy SSH interoperability); test status: not implemented

### MOBA-072

**Network gear offering only legacy KEX/host-key algorithms**

- Source(s): [Cisco Community thread](https://community.cisco.com/t5/network-management/ssh-into-a-switch-no-matching-key-exchange-method-found/m-p/5073995)
- Report date: 2024-04-19
- Affected version: n/a
- Verification: `server_side`; Severity: `medium`
- Reproduction (as reported): SSH to an old Cisco switch.
- Expected: Connect with explicit legacy opt-in.
- Actual: 'no matching key exchange method' with modern clients.
- Possible root cause: Old firmware.
- Known workaround: Enable legacy algorithms per host.
- MyTerm prevention: Per-host legacy profile with warning, never global.
- Regression test: REG-039 (Legacy SSH interoperability); test status: not implemented

### MOBA-073

**Resize requests from screen/tmux/reset not honoured**

- Source(s): [Mobatek release notes v8.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2015-08-03
- Affected version: < 8.1
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Run reset or a tmux/screen resize sequence.
- Expected: Handled per VT spec.
- Actual: Ignored/wrong.
- Possible root cause: VT gaps.
- Known workaround: Upgrade.
- MyTerm prevention: VT conformance tests (vttest/esctest).
- Regression test: REG-005 (Terminal resizing); test status: not implemented

### MOBA-074

**Residual text after resize, lines truncated after minimize, characters lost on split**

- Source(s): [Mobatek release notes v10.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v7.5](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v4.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2017-02-18
- Affected version: < 10.0
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Resize, minimize/restore, split a terminal with content.
- Expected: Clean redraw, no loss.
- Actual: Residual text, truncated lines, lost characters.
- Possible root cause: Grid reflow/damage bugs.
- Known workaround: Upgrade.
- MyTerm prevention: Damage-tracked renderer tests across resize/minimize.
- Regression test: REG-005 (Terminal resizing); test status: not implemented

### MOBA-075

**Curses applications redraw incorrectly after wrap issues**

- Source(s): [Mobatek release notes v25.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2025-01-18
- Affected version: < 25.0
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Run curses app with wrapping output.
- Expected: Correct screen.
- Actual: Bad redraw.
- Possible root cause: Wrap-pending state handling.
- Known workaround: Upgrade.
- MyTerm prevention: Wrap-pending conformance tests.
- Regression test: REG-005 (Terminal resizing); test status: not implemented

### MOBA-076

**Resize had no effect in split mode with remote monitoring**

- Source(s): [Mobatek release notes v20.5](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2020-11-01
- Affected version: < 20.5
- Verification: `historical_fixed`; Severity: `low`
- Reproduction (as reported): Split mode, monitoring on; resize.
- Expected: PTY resized.
- Actual: No effect.
- Possible root cause: Layout bug.
- Known workaround: Upgrade.
- MyTerm prevention: Overlays never change terminal size; resize propagated by layout engine.
- Regression test: REG-005 (Terminal resizing); test status: not implemented

### MOBA-077

**Freeze when resizing a CMD/PowerShell session on Windows 10**

- Source(s): [Mobatek release notes v8.2](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2015-09-12
- Affected version: < 8.2
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Resize window with CMD/PowerShell local terminal.
- Expected: Resized.
- Actual: Freeze.
- Possible root cause: Console resize deadlock.
- Known workaround: Upgrade.
- MyTerm prevention: ConPTY resize off UI thread; test on Windows CI.
- Regression test: REG-019 (Windows PTY compatibility); test status: not implemented

### MOBA-078

**Garbled or broken local terminal after SSH CLI error exit**

- Source(s): [Mobatek release notes v12.1](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v23.5](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2019-08-05
- Affected version: < 23.5
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Command-line SSH hits a network error or exits on error.
- Expected: Terminal state restored.
- Actual: Garbled output / broken tty.
- Possible root cause: Modes not reset on abnormal exit.
- Known workaround: Run reset.
- MyTerm prevention: Pane resets modes on transport death.
- Regression test: REG-053 (Terminal mode reset after abnormal exit); test status: not implemented

### MOBA-079

**Unicode problems in paths, fields, session names and tab titles**

- Source(s): [Mobatek release notes v20.4](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v23.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v20.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v21.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v8.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2020-10-25
- Affected version: various
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Install to/use a Unicode path or profile; use UTF-8 in session names, key paths, titles.
- Expected: Works.
- Actual: Failures with Unicode paths, garbled fields, title detection failing.
- Possible root cause: Narrow-string APIs.
- Known workaround: Use ASCII paths.
- MyTerm prevention: UTF-8/wide APIs throughout; non-ASCII fixtures on all OSes.
- Regression test: REG-042 (Unicode in UI fields, names and titles); test status: not implemented

### MOBA-080

**AltGr and international layout key bugs**

- Source(s): [Mobatek release notes v7.3](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v7.2](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v11.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2014-09-28
- Affected version: various
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): German/French layouts: AltGr+], pipe in macros; AltGr in RDP.
- Expected: Correct characters.
- Actual: Wrong/unrecorded keys; AltGr stuck in RDP.
- Possible root cause: Keyboard translation gaps.
- Known workaround: Upgrade.
- MyTerm prevention: Layout matrix tests.
- Regression test: REG-040 (Keyboard input mapping matrix); test status: not implemented

### MOBA-081

**Home/End, Shift+Arrow and function-key bugs (incl. Mosh, MultiExec)**

- Source(s): [Mobatek release notes v8.2](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v9.1](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v10.4](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2015-09-12
- Affected version: various
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Use Home/End/Shift+Arrows/F-keys in apps, Mosh or MultiExec.
- Expected: Correct sequences.
- Actual: Broken keys.
- Possible root cause: Keymap gaps.
- Known workaround: Upgrade.
- MyTerm prevention: Key-sequence golden tests per TERM mode.
- Regression test: REG-040 (Keyboard input mapping matrix); test status: not implemented

### MOBA-082

**UI keystrokes leaking into terminal or stuck modifiers**

- Source(s): [Mobatek release notes v20.3](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v4.4](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v7.4](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v20.5](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2020-07-19
- Affected version: various
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Press Escape in a popup; Enter after renaming a tab; use New tab shortcut; Escape in detached window.
- Expected: UI consumes its keys; nothing sent to terminal.
- Actual: Keys sent to terminal; Ctrl detected as stuck; detached window closed.
- Possible root cause: Event routing.
- Known workaround: Upgrade.
- MyTerm prevention: Focus/event routing tests; consumed events never forwarded.
- Regression test: REG-040 (Keyboard input mapping matrix); test status: not implemented

### MOBA-083

**Backspace sends 0x08 regardless of remote tty erase setting**

- Source(s): [herdr issue #5265 (byte-level capture)](https://github.com/herdrdev/herdr/issues/5265)
- Report date: 2026-10-14
- Affected version: current
- Verification: `confirmed`; Severity: `low`
- Reproduction (as reported): SSH from MobaXterm to Linux (erase ^?); press Backspace in a kitty-protocol app.
- Expected: DEL (0x7f) by default, configurable.
- Actual: 0x08 sent; some apps treat it as Ctrl+H.
- Possible root cause: Default Backspace mapping.
- Known workaround: Change backspace setting in MobaXterm.
- MyTerm prevention: Default DEL; per-session option; golden test.
- Regression test: REG-040 (Keyboard input mapping matrix); test status: not implemented

### MOBA-084

**Clipboard managers' Ctrl+V paste fails in terminal**

- Source(s): [Ditto issue #123](https://github.com/sabrogden/Ditto/issues/123)
- Report date: 2021-05-05
- Affected version: n/a
- Verification: `user_config`; Severity: `low`
- Reproduction (as reported): Paste from a clipboard manager that emulates Ctrl+V.
- Expected: Paste works.
- Actual: Fails by default (terminal uses other paste keys).
- Possible root cause: Ctrl+V reserved for terminal.
- Known workaround: Configure manager to send Shift+Insert.
- MyTerm prevention: Platform-standard paste shortcut available by default.
- Regression test: REG-040 (Keyboard input mapping matrix); test status: not implemented

### MOBA-085

**Wrong keyboard layout in X11-forwarded apps**

- Source(s): [Stack Overflow q58094833 (via search index)](https://stackoverflow.com/questions/58094833/wrong-keyboard-layout-when-using-mobaxterm-x11-forwarding)
- Report date: unknown (not visible to us)
- Affected version: unknown
- Verification: `user_config`; Severity: `low`
- Reproduction (as reported): Run an X11 app via forwarding with non-US layout.
- Expected: Layout matches host.
- Actual: Wrong layout until X11 keyboard setting changed.
- Possible root cause: X server keymap not auto-detected.
- Known workaround: Settings > X11 > Keyboard.
- MyTerm prevention: Auto-detect keymap.
- Regression test: REG-040 (Keyboard input mapping matrix); test status: not implemented

### MOBA-086

**tmux mouse/copy mode requires changing terminal settings**

- Source(s): [Reddit r/mobaxterm (via search index)](https://www.reddit.com/r/mobaxterm/comments/sb1ha8/use_tmux_mouse_copy_mode_with_mobaxterm/)
- Report date: 2022-01-23
- Affected version: unknown
- Verification: `user_config`; Severity: `low`
- Reproduction (as reported): Enable tmux mouse mode.
- Expected: Mouse works.
- Actual: Needs Terminal > Features settings change.
- Possible root cause: Defaults.
- Known workaround: Change terminal settings.
- MyTerm prevention: Sane mouse defaults; tmux in CI matrix.
- Regression test: REG-041 (Mouse reporting override); test status: not implemented

### MOBA-087

**Local selection/scroll lost when remote TUI enables mouse tracking/alt screen**

- Source(s): [Claude Code issue mirror (MobaXterm over SSH)](https://claudeissues.com/issue/71085-mouse-text-selection-and-history-scroll-broken-in-mobaxterm-after-v2-1-187)
- Report date: unknown (not visible to us)
- Affected version: current
- Verification: `server_side`; Severity: `medium`
- Reproduction (as reported): Run a TUI that enables mouse reporting over SSH.
- Expected: Shift-drag still selects; scrollback reachable.
- Actual: Selection and history scroll stopped working.
- Possible root cause: App enabled mouse/alt-screen modes.
- Known workaround: App-side setting.
- MyTerm prevention: Always-available modifier override.
- Regression test: REG-041 (Mouse reporting override); test status: not implemented

### MOBA-088

**Freeze when pasting while the clipboard owner is unresponsive**

- Source(s): [Mobatek release notes v26.4](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2026-06-11
- Affected version: < 26.4
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Paste while the app owning the clipboard hangs.
- Expected: Paste times out; UI responsive.
- Actual: Potential freeze.
- Possible root cause: Synchronous clipboard read on UI thread.
- Known workaround: Upgrade.
- MyTerm prevention: Clipboard reads async with timeout.
- Regression test: REG-036 (Paste and clipboard safety); test status: not implemented

### MOBA-089

**Paste confirmation dialog froze in MultiExec; not restored in detached tab**

- Source(s): [Mobatek release notes v26.3](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2026-04-10
- Affected version: < 26.3
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): MultiExec on; paste multi-line text.
- Expected: One confirmation for all targets.
- Actual: Dialog froze; not restored after app switch.
- Possible root cause: Modal per target.
- Known workaround: Upgrade.
- MyTerm prevention: Single broadcast-aware confirmation, in-pane.
- Regression test: REG-036 (Paste and clipboard safety); test status: not implemented

### MOBA-090

**Oversized paste crash risk and pipe overflow**

- Source(s): [Mobatek release notes v12.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v12.2](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2019-07-28
- Affected version: < 12.2
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Paste a very large buffer.
- Expected: Chunked with backpressure.
- Actual: Crash risk; pipe overflow (size limit removed, chunking added).
- Possible root cause: Unbounded write.
- Known workaround: Upgrade.
- MyTerm prevention: Chunked writes with flow control.
- Regression test: REG-036 (Paste and clipboard safety); test status: not implemented

### MOBA-091

**Bracketed paste of a password into OpenSSH prompt**

- Source(s): [Mobatek release notes v26.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2026-02-06
- Affected version: < 26.0
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Paste a password at an OpenSSH password prompt in local terminal.
- Expected: Password accepted.
- Actual: Bracketed-paste markers broke it.
- Possible root cause: Bracketed paste sent when not requested.
- Known workaround: Type password.
- MyTerm prevention: Bracketed paste only when DECSET 2004 active.
- Regression test: REG-036 (Paste and clipboard safety); test status: not implemented

### MOBA-092

**Keyboard paste delivered to the wrong terminal in detached mode**

- Source(s): [Mobatek release notes v8.3](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v8.2](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2015-10-31
- Affected version: < 8.3
- Verification: `historical_fixed`; Severity: `critical`
- Reproduction (as reported): Detach a tab; use paste shortcut.
- Expected: Paste into focused terminal only.
- Actual: Paste went to another terminal; MultiExec paste missed some.
- Possible root cause: Focus tracking across windows.
- Known workaround: Upgrade.
- MyTerm prevention: Input routed by focused pane ID; identity strip visible.
- Regression test: REG-011 (RDP keyboard focus); test status: not implemented

### MOBA-093

**Clipboard flushed by terminal search; clipboard unavailable during fast copy/paste**

- Source(s): [Mobatek release notes v7.2](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v22.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2014-08-04
- Affected version: < 22.0
- Verification: `historical_fixed`; Severity: `low`
- Reproduction (as reported): Search terminal; copy/paste quickly in editor.
- Expected: Clipboard untouched.
- Actual: Clipboard flushed / unavailable messages.
- Possible root cause: Clipboard misuse.
- Known workaround: Upgrade.
- MyTerm prevention: Clipboard writes only on explicit copy.
- Regression test: REG-036 (Paste and clipboard safety); test status: not implemented

### MOBA-094

**VNC sessions locked the clipboard**

- Source(s): [Mobatek release notes v26.5](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2026-09-11
- Affected version: < 26.5
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Open a VNC session; use clipboard elsewhere.
- Expected: Clipboard usable.
- Actual: Clipboard locked.
- Possible root cause: Clipboard handle held open.
- Known workaround: Upgrade.
- MyTerm prevention: Short-lived clipboard access.
- Regression test: REG-036 (Paste and clipboard safety); test status: not implemented

### MOBA-095

**Copied address from chat inserted a newline into host field**

- Source(s): [Mobatek release notes v26.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2026-03-06
- Affected version: < 26.1
- Verification: `historical_fixed`; Severity: `low`
- Reproduction (as reported): Copy an IP from a chat app; paste into host field.
- Expected: Trimmed host.
- Actual: Newline inserted.
- Possible root cause: No input sanitising.
- Known workaround: Upgrade.
- MyTerm prevention: Trim/validate single-line fields.
- Regression test: REG-036 (Paste and clipboard safety); test status: not implemented

### MOBA-096

**High memory after many long pastes or a terminal detached for hours**

- Source(s): [Mobatek release notes v26.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2026-03-06
- Affected version: < 26.1
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Paste long text repeatedly; leave a detached terminal for hours.
- Expected: Bounded memory.
- Actual: High memory use.
- Possible root cause: Leak/unbounded buffers.
- Known workaround: Restart app.
- MyTerm prevention: 24 h soak test with memory bound.
- Regression test: REG-037 (Long-uptime memory soak); test status: not implemented

### MOBA-097

**App becomes unresponsive after hours of use**

- Source(s): [r/mobaxterm listing (via search index; mirror)](https://reddit.sudovanilla.org/r/mobaxterm/top)
- Report date: 2026
- Affected version: unknown
- Verification: `unverified`; Severity: `high`
- Reproduction (as reported): Use MobaXterm for several hours.
- Expected: Stable.
- Actual: Complete freeze; poster feels it happens sooner with heavier use.
- Possible root cause: Unknown (possible leak).
- Known workaround: Restart.
- MyTerm prevention: Soak tests; watchdog for UI-thread stalls.
- Regression test: REG-037 (Long-uptime memory soak); test status: not implemented

### MOBA-098

**High CPU while the reconnection message waited for input**

- Source(s): [Mobatek release notes v8.5](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2015-12-19
- Affected version: < 8.5
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Let a session disconnect; leave the reconnect prompt.
- Expected: ~0 % CPU.
- Actual: High CPU.
- Possible root cause: Busy loop.
- Known workaround: Upgrade.
- MyTerm prevention: Event-driven waits; idle CPU test.
- Regression test: REG-038 (Idle and waiting-state CPU); test status: not implemented

### MOBA-099

**Terminal CPU consumption high before 20.0**

- Source(s): [Mobatek blog, 20.0 release](https://blog.mobatek.net/post/mobaxterm-new-release-20.0); [Mobatek release notes v20.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2020-02-15
- Affected version: < 20.0
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Run several terminals.
- Expected: Low CPU.
- Actual: Vendor states terminal CPU use was greatly decreased in 20.0.
- Possible root cause: Rendering/polling.
- Known workaround: Upgrade.
- MyTerm prevention: Render on damage only; idle 0 %.
- Regression test: REG-038 (Idle and waiting-state CPU); test status: not implemented

### MOBA-100

**Closing sessions that share a gateway disconnected the remaining ones**

- Source(s): [Mobatek release notes v26.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2026-02-06
- Affected version: < 26.0
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Open several sessions via one jump host; close some.
- Expected: Others stay connected.
- Actual: Remaining sessions disconnected.
- Possible root cause: Shared gateway refcount bug.
- Known workaround: Upgrade.
- MyTerm prevention: Refcounted jump transports with isolation tests.
- Regression test: REG-015 (Session isolation); test status: not implemented

### MOBA-101

**Duplicated session with jump host closed when the original closed**

- Source(s): [Mobatek release notes v21.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2021-04-20
- Affected version: < 21.1
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Duplicate a jump-host session; close the original.
- Expected: Duplicate stays.
- Actual: Duplicate closed.
- Possible root cause: Shared ownership.
- Known workaround: Upgrade.
- MyTerm prevention: Same as above.
- Regression test: REG-015 (Session isolation); test status: not implemented

### MOBA-102

**Race when stopping a slow SSH session while another starts**

- Source(s): [Mobatek release notes v23.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2023-04-01
- Affected version: < 23.1
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Start a slow session; stop it immediately while another starts.
- Expected: Independent.
- Actual: Race condition.
- Possible root cause: Shared connection state.
- Known workaround: Upgrade.
- MyTerm prevention: Per-session state machines; loom/stress tests.
- Regression test: REG-015 (Session isolation); test status: not implemented

### MOBA-103

**Reconnect issues with gateways (gateway not reconnected first; telnet/rsh via gateway)**

- Source(s): [Mobatek release notes v11.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v21.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2018-11-01
- Affected version: < 21.0
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Reconnect a session whose gateway dropped.
- Expected: Gateway re-established first.
- Actual: Reconnect failed.
- Possible root cause: Reconnect ignored hop chain.
- Known workaround: Upgrade.
- MyTerm prevention: Reconnect walks the hop chain.
- Regression test: REG-006 (Network interruption); test status: not implemented

### MOBA-104

**Scrollback erased on telnet/rlogin reconnect**

- Source(s): [Mobatek release notes v9.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2016-05-04
- Affected version: < 9.0
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Reconnect a telnet/rlogin session.
- Expected: Scrollback kept with a reconnect marker.
- Actual: Scrollback erased.
- Possible root cause: Terminal recreated.
- Known workaround: Upgrade.
- MyTerm prevention: Reconnect reuses the pane's grid.
- Regression test: REG-006 (Network interruption); test status: not implemented

### MOBA-105

**SSH disconnects after laptop sleep where PuTTY stays connected**

- Source(s): [LinuxQuestions thread (via search index; page blocked)](https://www.linuxquestions.org/questions/linux-networking-3/mobaxterm-ssh-client-stay-connected-after-sleep-4175717456/)
- Report date: unknown (not visible to us)
- Affected version: unknown
- Verification: `unverified`; Severity: `medium`
- Reproduction (as reported): Connect, sleep laptop, resume.
- Expected: Session survives short sleeps or shows clear state.
- Actual: Disconnected (PuTTY survived per poster).
- Possible root cause: Unknown (keepalive timing on resume).
- Known workaround: Use tmux; keepalive.
- MyTerm prevention: Sleep/wake state handling; no aggressive keepalive on resume.
- Regression test: REG-018 (Sleep and wake); test status: not implemented

### MOBA-106

**Idle drops despite keepalive; setting only effective after restart**

- Source(s): [Stack Overflow q57385896 (via search index)](https://stackoverflow.com/questions/57385896/mobaxterm-how-to-prevent-ssh-session-from-exiting)
- Report date: unknown (not visible to us)
- Affected version: unknown
- Verification: `unverified`; Severity: `medium`
- Reproduction (as reported): Enable SSH keepalive; leave idle.
- Expected: Session stays; settings apply immediately.
- Actual: Drops; needed restart; toggling helped temporarily.
- Possible root cause: Unknown; server ClientAlive settings may dominate.
- Known workaround: Restart after change.
- MyTerm prevention: Settings hot-apply; keepalive per session.
- Regression test: REG-006 (Network interruption); test status: not implemented

### MOBA-107

**Potential freeze after restarting a terminal session**

- Source(s): [Mobatek release notes v10.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2017-02-18
- Affected version: < 10.0
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Restart a terminal session.
- Expected: Restarts.
- Actual: Possible freeze.
- Possible root cause: Teardown/start race.
- Known workaround: Upgrade.
- MyTerm prevention: Restart = teardown + fresh state machine.
- Regression test: REG-006 (Network interruption); test status: not implemented

### MOBA-108

**Crash with SSH tunnels and gateways after sleep/hibernate**

- Source(s): [Mobatek release notes v12.2](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2019-09-17
- Affected version: < 12.2
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Run tunnels through gateways; sleep/hibernate; resume.
- Expected: Tunnels report state and recover.
- Actual: Crash.
- Possible root cause: Stale handles after resume.
- Known workaround: Upgrade.
- MyTerm prevention: Sleep/wake tests for tunnels.
- Regression test: REG-018 (Sleep and wake); test status: not implemented

### MOBA-109

**Tunnel auto-reconnect failed after a network cut**

- Source(s): [Mobatek release notes v12.2](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2019-09-17
- Affected version: < 12.2
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Cut network while tunnel active.
- Expected: Auto-reconnect with backoff.
- Actual: Did not reconnect.
- Possible root cause: Reconnect state bug.
- Known workaround: Upgrade.
- MyTerm prevention: Tunnel state machine with bounded backoff.
- Regression test: REG-012 (Tunnel lifecycle); test status: not implemented

### MOBA-110

**Tunnels started twice; app could not quit with half-started tunnel; pending after close**

- Source(s): [Mobatek release notes v12.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v9.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2019-07-28
- Affected version: < 12.0
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Start tunnels rapidly; quit during start.
- Expected: Single instance; clean quit.
- Actual: Double start; stuck quit; app left pending.
- Possible root cause: No idempotent start/cancel.
- Known workaround: Upgrade.
- MyTerm prevention: Idempotent start/stop; cancel tokens; orphan check.
- Regression test: REG-012 (Tunnel lifecycle); test status: not implemented

### MOBA-111

**Tunnel concurrency bugs (parallel start, two remote forwards on one gateway, deletion indexing)**

- Source(s): [Mobatek release notes v7.2](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v20.4](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v7.3](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2014-08-04
- Affected version: < 20.4
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Start many tunnels; two -R forwards on one gateway; delete a tunnel.
- Expected: All work.
- Actual: Compatibility issues; assertion; index issue.
- Possible root cause: Shared mutable state.
- Known workaround: Upgrade.
- MyTerm prevention: Property tests over tunnel lists.
- Regression test: REG-012 (Tunnel lifecycle); test status: not implemented

### MOBA-112

**IPv6 / short hostname / proxy+jump combination failures**

- Source(s): [Mobatek release notes v24.4](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v24.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v20.3](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v22.2](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v22.3](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2024-12-08
- Affected version: < 24.4
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Gateways with IPv6 enabled but loopback unreachable; short names; IPv6 via jump; SOCKS + jump; AWS SSM proxy; X11 via proxy.
- Expected: All connect.
- Actual: Browser/SFTP/session failures in these combos.
- Possible root cause: Internal loopback plumbing and resolver assumptions.
- Known workaround: Upgrade.
- MyTerm prevention: No internal loopback hops; topology test matrix.
- Regression test: REG-054 (Network topology matrix); test status: not implemented

### MOBA-113

**Jump-host credentials and 'Connect as' failures**

- Source(s): [Mobatek release notes v24.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v21.5](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2024-03-08
- Affected version: < 24.0
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Use jump-host credentials not attached to a session; 'Connect as' with jump host.
- Expected: Works.
- Actual: Failed.
- Possible root cause: Credential lookup per hop.
- Known workaround: Upgrade.
- MyTerm prevention: Per-hop identity model.
- Regression test: REG-054 (Network topology matrix); test status: not implemented

### MOBA-114

**X11 forwarding failures (DISPLAY unset, via proxy, Xfixes off, Matlab arrow keys)**

- Source(s): [Mobatek release notes v25.1](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v22.2](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v22.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2025-03-15
- Affected version: < 25.1
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Enable X11 forwarding with DISPLAY unset or through proxy.
- Expected: Works.
- Actual: Failed; server errors; arrow keys blocked.
- Possible root cause: Integration gaps.
- Known workaround: Upgrade.
- MyTerm prevention: X11 forwarding matrix tests.
- Regression test: REG-046 (X11 forwarding); test status: not implemented

### MOBA-115

**'X11 proxy: Authorisation not recognised' after sudo/su**

- Source(s): [kerneltalks guide](https://kerneltalks.com/troubleshooting/mobaxterm-x11-proxy-authorisation-not-recognised/)
- Report date: unknown (not visible to us)
- Affected version: n/a
- Verification: `user_config`; Severity: `low`
- Reproduction (as reported): SSH with X11, sudo to another user, start an X app.
- Expected: Actionable hint.
- Actual: Auth error.
- Possible root cause: Cookie belongs to login user.
- Known workaround: xauth add cookie for target user.
- MyTerm prevention: Diagnose cookie mismatch and show fix.
- Regression test: REG-046 (X11 forwarding); test status: not implemented

### MOBA-116

**Snap-packaged apps cannot open forwarded display**

- Source(s): [cmaven blog](https://cmaven.github.io/en/etc/mobaxterm-firefox-x11-forwarding/)
- Report date: unknown (not visible to us)
- Affected version: n/a
- Verification: `server_side`; Severity: `low`
- Reproduction (as reported): Run a Snap app over X11 forwarding.
- Expected: Displays.
- Actual: Cannot open display (TCP display vs socket cookie).
- Possible root cause: Snap confinement.
- Known workaround: Per blog: adjust xauth entries.
- MyTerm prevention: Doc + diagnostic.
- Regression test: REG-046 (X11 forwarding); test status: not implemented

### MOBA-117

**Copy to clipboard from TUI over X11 forwarding does not reach Windows**

- Source(s): [salt-radar issue #201](https://github.com/naqoyqatsi83/salt-radar/issues/201)
- Report date: 2026-11-09
- Affected version: unknown
- Verification: `unverified`; Severity: `low`
- Reproduction (as reported): Use xclip-based copy in a TUI over X11 forwarding.
- Expected: Text in local clipboard.
- Actual: Copy didn't work (under investigation by that project).
- Possible root cause: Unknown; may be app-side.
- Known workaround: Use OSC 52.
- MyTerm prevention: Support OSC 52 (opt-in, size-limited) and X11 selection bridging.
- Regression test: REG-046 (X11 forwarding); test status: not implemented

### MOBA-118

**RDP and terminal focus problems (app switching, detached windows, startup)**

- Source(s): [Mobatek release notes v9.1](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v8.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v8.6](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v8.2](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2016-07-01
- Affected version: various
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Switch apps into RDP; spawn SSH from detached window; start terminals.
- Expected: Correct focus, no theft.
- Actual: Focus lost; taskbar flashing.
- Possible root cause: Focus management.
- Known workaround: Click into window.
- MyTerm prevention: No background event moves focus.
- Regression test: REG-011 (RDP keyboard focus); test status: not implemented

### MOBA-119

**RDP DPI scaling and resolution errors**

- Source(s): [Mobatek release notes v21.5](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v20.6](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v8.5](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2021-11-25
- Affected version: < 21.5
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): RDP at 150 % local DPI with autoscale; DPI adaptation; 4K monitors.
- Expected: Correct scaling.
- Actual: Wrong resolution / DPI not adapted / display glitches.
- Possible root cause: DPI handling.
- Known workaround: Upgrade.
- MyTerm prevention: High-DPI matrix.
- Regression test: REG-021 (High-DPI environments); test status: not implemented

### MOBA-120

**RDP sessions closing or mis-sized (fit-to-window, early start, monitoring bar)**

- Source(s): [Mobatek release notes v21.5](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v21.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v12.3](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2021-11-25
- Affected version: < 21.5
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Use fit-to-window with reconnect message disabled; start RDP right after launch.
- Expected: Stable session, correct size.
- Actual: Session closed; resolution not applied; wrong size.
- Possible root cause: Resize/reconnect logic.
- Known workaround: Upgrade.
- MyTerm prevention: RDP resize tests.
- Regression test: REG-011 (RDP keyboard focus); test status: not implemented

### MOBA-121

**Windows opening off-screen or on wrong monitor**

- Source(s): [Mobatek release notes v8.4](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v10.4](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v9.4](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v10.5](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v9.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2015-11-20
- Affected version: various
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Negative monitor coordinates; maximize on second monitor; detach; change monitors.
- Expected: Visible windows.
- Actual: Fullscreen wrong; off-screen detached windows; editor on wrong monitor.
- Possible root cause: Saved geometry not validated.
- Known workaround: Reset layout.
- MyTerm prevention: Clamp geometry to current monitors.
- Regression test: REG-049 (Window placement across monitor changes); test status: not implemented

### MOBA-122

**Session copied between trees lost if app closed right after**

- Source(s): [Mobatek release notes v20.4](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2020-10-25
- Affected version: < 20.4
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Copy session from CUSTOM to USER tree; close app.
- Expected: Persisted.
- Actual: Copy lost.
- Possible root cause: Deferred write.
- Known workaround: Upgrade.
- MyTerm prevention: Atomic, immediate persistence (WAL).
- Regression test: REG-013 (Configuration persistence); test status: not implemented

### MOBA-123

**VNC/Telnet/FTP passwords lost after restart**

- Source(s): [Mobatek release notes v11.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2018-11-01
- Affected version: < 11.0
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Save passwords; restart.
- Expected: Still available.
- Actual: Lost.
- Possible root cause: Storage bug.
- Known workaround: Upgrade.
- MyTerm prevention: Keychain round-trip tests per protocol.
- Regression test: REG-022 (Credential storage unavailable); test status: not implemented

### MOBA-124

**Config problems on synced (OneDrive) or non-writable locations**

- Source(s): [Mobatek release notes v12.4](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v9.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2019-12-01
- Affected version: < 12.4
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Run from OneDrive on multiple PCs; read-only config.
- Expected: Safe concurrent use / clear error.
- Actual: Problems; poor detection of non-writable config.
- Possible root cause: No locking.
- Known workaround: Upgrade.
- MyTerm prevention: File locking + clear error states.
- Regression test: REG-013 (Configuration persistence); test status: not implemented

### MOBA-125

**New sessions not written to Bookmarks section**

- Source(s): [openSUSE forum](https://forums.opensuse.org/t/mobaxterm-sessions-not-getting-saved-in-bookmarks/109634)
- Report date: unknown (not visible to us)
- Affected version: unknown
- Verification: `unverified`; Severity: `medium`
- Reproduction (as reported): Create sessions; restart.
- Expected: Saved.
- Actual: Sessions gone after restart (single report).
- Possible root cause: Unknown.
- Known workaround: Export sessions.
- MyTerm prevention: Persistence tests.
- Regression test: REG-013 (Configuration persistence); test status: not implemented

### MOBA-126

**Master password reset deletes macro steps**

- Source(s): [Reddit r/mobaxterm (via search index)](https://www.reddit.com/r/mobaxterm/comments/1k1fbbu/master_password_reset_and_loss_of_macros_steps/); [Stack Overflow q67187038 (via search index)](https://stackoverflow.com/questions/67187038/how-to-change-mobaxterm-session-password)
- Report date: 2025-04-17
- Affected version: unknown
- Verification: `unverified`; Severity: `medium`
- Reproduction (as reported): Reset master password with vendor tool.
- Expected: Only secrets lost, with warning.
- Actual: Saved passwords lost and macro steps blanked; old ini restore didn't bring them back (poster cites vendor support).
- Possible root cause: Macros encrypted with master key.
- Known workaround: None.
- MyTerm prevention: Encrypt only secrets; reset never touches non-secret data.
- Regression test: REG-048 (Vault reset preserves non-secret data); test status: not implemented

### MOBA-127

**Master password prompt logic bugs**

- Source(s): [Mobatek release notes v20.1](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v25.1](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v7.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2020-02-28
- Affected version: various
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Set storage to never; disable saving; no master set.
- Expected: No prompt.
- Actual: Prompted at every startup; change blocked; prompt with none set.
- Possible root cause: State logic.
- Known workaround: Upgrade.
- MyTerm prevention: Vault state machine tests.
- Regression test: REG-048 (Vault reset preserves non-secret data); test status: not implemented

### MOBA-128

**Per-session settings leaking into defaults or not resetting**

- Source(s): [Mobatek release notes v25.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v22.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v20.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2025-01-18
- Affected version: < 25.0
- Verification: `historical_fixed`; Severity: `medium`
- Reproduction (as reported): Launch session with expert options; edit SOCKS settings; switch credentials.
- Expected: Scoped settings.
- Actual: Options applied to defaults; proxy/user not reset.
- Possible root cause: Shared mutable settings.
- Known workaround: Upgrade.
- MyTerm prevention: Layered settings with tests.
- Regression test: REG-055 (Settings scope isolation); test status: not implemented

### MOBA-129

**Import bugs (PuTTY % in username, .moba bookmarks)**

- Source(s): [Mobatek release notes v25.1](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v10.5](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2025-03-15
- Affected version: < 25.1
- Verification: `historical_fixed`; Severity: `low`
- Reproduction (as reported): Import PuTTY session with % in username; open saved .moba.
- Expected: Imports correctly.
- Actual: Failed.
- Possible root cause: Escaping.
- Known workaround: Upgrade.
- MyTerm prevention: Fuzzed importers with round-trip.
- Regression test: REG-025 (Untrusted import files); test status: not implemented

### MOBA-130

**MobaXterm.ini backups failed with some archivers**

- Source(s): [Mobatek release notes v10.7](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2018-07-01
- Affected version: < 10.7
- Verification: `historical_fixed`; Severity: `low`
- Reproduction (as reported): Back up config with 7-Zip.
- Expected: Restorable.
- Actual: Didn't work.
- Possible root cause: Format.
- Known workaround: Upgrade.
- MyTerm prevention: Standard export with integrity check.
- Regression test: REG-013 (Configuration persistence); test status: not implemented

### MOBA-131

**Remote editing of multiple files with the same name**

- Source(s): [Mobatek release notes v11.0](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2018-11-01
- Affected version: < 11.0
- Verification: `historical_fixed`; Severity: `critical`
- Reproduction (as reported): Open two remote files with the same name for editing.
- Expected: Each saves to its own path.
- Actual: Broken (vendor fix).
- Possible root cause: Temp files keyed by filename.
- Known workaround: Upgrade.
- MyTerm prevention: Temp keyed by host+identity+path.
- Regression test: REG-044 (Remote-edit identity); test status: not implemented

### MOBA-132

**Spurious rename prompt and issues editing several remote files**

- Source(s): [Mobatek release notes v21.0](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v21.3](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2021-03-06
- Affected version: < 21.3
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Edit a file, click another in browser; edit many files in SCP mode.
- Expected: Clean.
- Actual: Rename popup; potential issues.
- Possible root cause: Edit-session tracking.
- Known workaround: Upgrade.
- MyTerm prevention: Same + conflict detection.
- Regression test: REG-044 (Remote-edit identity); test status: not implemented

### MOBA-133

**Serial session display/config bugs (speed shown wrong, named pipes)**

- Source(s): [Mobatek release notes v20.1](https://mobaxterm.mobatek.net/download-home-edition.html); [Mobatek release notes v21.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2020-02-28
- Affected version: < 21.1
- Verification: `historical_fixed`; Severity: `low`
- Reproduction (as reported): Switch serial sessions; use named pipes.
- Expected: Correct.
- Actual: Wrong speed shown; COM pattern lost.
- Possible root cause: UI state.
- Known workaround: Upgrade.
- MyTerm prevention: Serial settings round-trip tests.
- Regression test: REG-047 (Serial device lifecycle); test status: not implemented

### MOBA-134

**USB-serial adapter replug changes COM port and leaves session dead**

- Source(s): [Microsoft Q&A (FTDI + MobaXterm)](https://learn.microsoft.com/en-us/answers/questions/2182959/com-port-issue-in-windows-os)
- Report date: unknown (not visible to us)
- Affected version: n/a
- Verification: `os_limitation`; Severity: `medium`
- Reproduction (as reported): Unplug/replug adapter.
- Expected: Clear state; reconnect to new port.
- Actual: Session dead; port renumbered.
- Possible root cause: OS assigns new COM.
- Known workaround: Reopen on new port.
- MyTerm prevention: Detect removal, match by USB serial number.
- Regression test: REG-047 (Serial device lifecycle); test status: not implemented

### MOBA-135

**Break signal unreliable over some USB-serial chipsets**

- Source(s): [Cisco Community thread](https://community.cisco.com/t5/network-management/rommon-gt-can-t-send-the-break-signal-gt-usb-adapter/m-p/3388745/highlight/true)
- Report date: 2018-05-24
- Affected version: n/a
- Verification: `os_limitation`; Severity: `medium`
- Reproduction (as reported): Send break to Cisco ROMMON via USB adapter.
- Expected: Break delivered.
- Actual: Not delivered on some chipsets.
- Possible root cause: Driver/chipset.
- Known workaround: Use native port or other adapter.
- MyTerm prevention: Break with duration control and failure reporting.
- Regression test: REG-047 (Serial device lifecycle); test status: not implemented

### MOBA-136

**MSI upgrade deleted old files without installing new ones**

- Source(s): [Mobatek release notes v20.2](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: 2020-04-10
- Affected version: < 20.2
- Verification: `historical_fixed`; Severity: `high`
- Reproduction (as reported): Upgrade via MSI.
- Expected: New version installed.
- Actual: Old removed, new missing.
- Possible root cause: Installer sequencing.
- Known workaround: Reinstall.
- MyTerm prevention: Verify-then-swap update.
- Regression test: REG-052 (Update integrity); test status: not implemented

### MOBA-137

**winget upgrade replaced Professional with Home edition**

- Source(s): [winget-pkgs issue #127134](https://github.com/microsoft/winget-pkgs/issues/127134)
- Report date: 2023-11-17
- Affected version: 23.x
- Verification: `unverified`; Severity: `low`
- Reproduction (as reported): winget upgrade --all.
- Expected: Same edition upgraded.
- Actual: Pro overwritten by Home (package-manifest issue).
- Possible root cause: Shared package identity.
- Known workaround: Exclude from winget.
- MyTerm prevention: Single edition; channel pinning.
- Regression test: REG-052 (Update integrity); test status: not implemented

### MOBA-138

**Manual update check always reported outdated**

- Source(s): [Mobatek release notes v10.1](https://mobaxterm.mobatek.net/download-home-edition.html)
- Report date: unknown (not visible to us)
- Affected version: 10.0 (fixed in internal 10.1)
- Verification: `historical_fixed`; Severity: `low`
- Reproduction (as reported): Check for updates.
- Expected: Correct result.
- Actual: Always outdated.
- Possible root cause: Version compare.
- Known workaround: Ignore.
- MyTerm prevention: Signed metadata + semver compare tests.
- Regression test: REG-052 (Update integrity); test status: not implemented

### MOBA-139

**Home edition caps: 12 sessions, 2 SSH tunnels, 4 macros**

- Source(s): [FileHorse listing](https://www.filehorse.com/download-mobaxterm); [FitGap comparison](https://us.fitgap.com/products/mobaxterm)
- Report date: unknown (not visible to us)
- Affected version: Home edition
- Verification: `feature_request`; Severity: `medium`
- Reproduction (as reported): Save a 13th session in Home edition.
- Expected: No limit.
- Actual: Capped; Professional removes caps.
- Possible root cause: Licensing.
- Known workaround: Buy Professional.
- MyTerm prevention: Everything free, no caps.
- Regression test: REG-050 (No artificial limits at scale); test status: not implemented

### MOBA-140

**No macOS or Linux version**

- Source(s): [Setapp article](https://setapp.com/how-to/mobaxterm-alternative-mac)
- Report date: unknown (not visible to us)
- Affected version: all
- Verification: `feature_request`; Severity: `high`
- Reproduction (as reported): Try to run MobaXterm on macOS/Linux.
- Expected: Native app.
- Actual: Windows only (Wine/VM workarounds).
- Possible root cause: Product scope.
- Known workaround: Other tools.
- MyTerm prevention: Native on all three OSes.
- Regression test: REG-051 (Cross-platform feature parity); test status: not implemented
