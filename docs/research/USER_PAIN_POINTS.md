# MobaXterm user pain points (T1.2)

Research date: 2026-11-27. Built from the 140 records in [`MOBAXTERM_BUG_DATABASE.md`](MOBAXTERM_BUG_DATABASE.md)
(Mobatek version history 2008–2026, CVE records, HPC/university documentation, Stack Exchange, Reddit, GitHub, vendor forums).
The method and its limits are described in that file. Most important: Reddit and Stack Exchange were read only through search snippets and mirrors.

## Scoring

**Score = Frequency × Severity** (each 1–5).
- **Frequency** is based on how many independent records exist, whether the vendor had to fix the class more than once (recurrence), and how many different communities report it.
  1 = a single report · 3 = several vendor fixes, or 2+ communities · 5 = recurring across many releases and documented by institutions.
- **Severity** follows the worst credible outcome. 5 = wrong host, data loss or security compromise · 4 = freeze or blocked work · 3 = degraded but workable · 2 = annoyance.

This is a judgement-based ranking, not a survey. No vote or download counts were available.

## Ranked pain points

| # | Pain point | F | S | Score | Evidence (records) | MyTerm guard |
|---|---|---|---|---|---|---|
| 1 | **The SFTP side browser stalls or freezes the terminal or the whole app** (blank browser, uploads stuck at 0 %, multi-second freezes with lost keystrokes, hangs after failed auth) | 5 | 4 | **20** | MOBA-001…011, 021, 097 | REG-001, REG-002, REG-015, REG-017 |
| 2 | **Duplicate MFA and password prompts**: the file browser and every transfer open extra authenticated connections, and prompts get hidden behind windows | 5 | 4 | **20** | MOBA-030…037, 040, 042 | REG-008, REG-043 |
| 3 | **The file browser points at a different host or path than the terminal** (nested ssh, duplicate sessions, fast tab switching, login-script output) | 4 | 5 | **20** | MOBA-023…029 | REG-026, REG-004 |
| 4 | **Credential and secret handling weaknesses** (reversible stored passwords, zero IV, keys left in memory, cancelled prompt sending a password, missing host-key check on SFTP) | 4 | 5 | **20** | MOBA-038, 039, 050, 055…057 | REG-027, REG-028, REG-029, REG-032 |
| 5 | **Remote code execution / attack surface** (URI handler injection, unauthenticated X11/Telnet/TFTP servers, DLL hijacking, bundled vulnerable OpenSSL/bash/curl) | 4 | 5 | **20** | MOBA-058…069 | REG-033, REG-034, REG-035, REG-056, REG-025 |
| 6 | **Transfer integrity** (truncated symlink downloads, ASCII-mode corruption, >4 GB, lost permissions and timestamps) | 3 | 5 | **15** | MOBA-012…020, 022 | REG-003, REG-045, REG-016 |
| 7 | **Jump host / gateway fragility** (closing one session drops others, clones die with the original, reconnect ignores the hop chain, IPv6/proxy/short-name combinations) | 3 | 4 | **12** | MOBA-100…103, 112, 113 | REG-015, REG-006, REG-054 |
| 8 | **Disconnects around idle, sleep, VPN and keepalive** | 4 | 3 | **12** | MOBA-006, 104…108 | REG-006, REG-018 |
| 9 | **Paste and clipboard hazards** (paste into the wrong terminal, freezes in paste confirmation, oversized-paste crashes, locked clipboard) | 3 | 4 | **12** | MOBA-088…095 | REG-036, REG-011 |
| 10 | **Long-uptime degradation** (memory growth after long pastes or hours detached, freezes after hours, CPU while idle) | 3 | 4 | **12** | MOBA-096…099 | REG-037, REG-038 |
| 11 | **Windows-only, with caps in the free edition** (12 sessions, 2 tunnels, 4 macros) | 4 | 3 | **12** | MOBA-139, 140 | REG-050, REG-051 |
| 12 | **Remote editor saves to the wrong file** (same-name files, spurious rename prompts) | 2 | 5 | **10** | MOBA-131, 132 | REG-044, REG-010 |
| 13 | **Tunnel lifecycle** (double start, cannot quit while starting, no reconnect after network cut, crash after sleep) | 3 | 3 | **9** | MOBA-108…111 | REG-012, REG-018 |
| 14 | **Legacy network gear** (ssh-rsa, dh-group1/14-sha1, misleading legacy messages) | 3 | 3 | **9** | MOBA-071, 072 | REG-039 |
| 15 | **RDP focus, DPI and multi-monitor** | 3 | 3 | **9** | MOBA-118…121 | REG-011, REG-021, REG-049 |
| 16 | **Configuration and master-password data loss** (sessions lost if the app closes right after a change, macros blanked by a vault reset, settings leaking into defaults) | 2 | 4 | **8** | MOBA-122…130 | REG-013, REG-048, REG-055, REG-022 |
| 17 | **Terminal rendering after resize, wrap or abnormal exit** | 3 | 2 | **6** | MOBA-073…078 | REG-005, REG-019, REG-053 |
| 18 | **Keyboard and mouse mapping** (AltGr, Home/End, Backspace ^H, UI keys leaking into the terminal, tmux mouse, mouse-tracking override) | 3 | 2 | **6** | MOBA-080…087 | REG-040, REG-041 |
| 19 | **X11 forwarding friction** (xauth under sudo, Snap apps, DISPLAY unset, proxy) | 3 | 2 | **6** | MOBA-114…117 | REG-046 |
| 20 | **Serial consoles** (USB replug, break signal, settings display) | 2 | 2 | **4** | MOBA-133…135 | REG-047 |

Rows 1–5 tie at 20. They are ordered by how directly they hit the daily workflow. Rows 1–3 share one root cause: **MobaXterm runs the file browser as a separate, loosely coupled SSH connection**. One authenticated transport per session, with SFTP as a channel on it, removes three top pain points at once (ADR candidate for the SSH/SFTP review gate).

## Evidence highlights

- **Duplicate MFA is documented as expected behaviour** by HPC sites. [Alliance Canada](https://docs.alliancecan.ca/wiki/Multifactor_authentication) says the terminal and the file browser are separate connections, and the left pane can need up to three authenticated connections. It also says hidden MFA windows can cause indefinite hangs. [University of Hawaii](https://uhawaii.atlassian.net/wiki/x/MwArKw) and [NeSI](https://docs.nesi.org.nz/General/FAQs/Why_cant_I_log_in_using_MobaXTerm) tell users to disable the SFTP browser or to pin an older version.
- **Follow-terminal sync bugs recur**: fixed in 10.9, 11.0, 20.4, 26.0 and 26.4 ([version history](https://mobaxterm.mobatek.net/download-home-edition.html)). The vendor documentation still labels path following as experimental. The nested-ssh case ([Super User](https://superuser.com/questions/1804247/mobaxterm-file-browser-not-following-terminal-after-multiple-ssh-hops)) shows that following the prompt is not a safe way to identify the host.
- **Security record**: at least 15 CVEs against MobaXterm or its bundled components, including key recovery ([CVE-2024-31497](https://nvd.nist.gov/vuln/detail/CVE-2024-31497)), a missing SFTP host-key check ([CVE-2022-38336](https://nvd.nist.gov/vuln/detail/CVE-2022-38336)), a password sent on cancel ([CVE-2022-38337](https://nvd.nist.gov/vuln/detail/CVE-2022-38337)), URI-handler RCE ([CVE-2019-13475](https://nvd.nist.gov/vuln/detail/CVE-2019-13475)) and a zero-IV password store ([CVE-2025-0714](https://nvd.nist.gov/vuln/detail/CVE-2025-0714)). Public tooling extracts saved credentials ([Rapid7 module](https://www.rapid7.com/db/modules/post/windows/gather/credentials/moba_xterm)).
- **Freezes**: users on Reddit and Stack Overflow describe freezes lasting seconds, and whole-app hangs. One user reported that disabling the SSH browser fixed startup freezes ([r/mobaxterm](https://www.reddit.com/r/mobaxterm/comments/tc6fkk/how_to_troubleshoot_random_freezes_in_ssh_and/), a single report, unverified).

## Top requested features (what users want from a replacement)

Sources: reviews, articles comparing alternatives, and GitHub issue trackers of projects that explicitly aim to replace MobaXterm (Nov 2026). The last group shows what migrating users ask for. It does not measure how many users want each feature.

| # | Feature | Evidence |
|---|---|---|
| 1 | **Native macOS and Linux versions** | [Setapp](https://setapp.com/how-to/mobaxterm-alternative-mac) (no macOS build); MOBA-140 |
| 2 | **No session, tunnel or macro caps** | [FileHorse](https://www.filehorse.com/download-mobaxterm), [FitGap](https://us.fitgap.com/products/mobaxterm); MOBA-139 |
| 3 | **Import from MobaXterm (.mxtsessions/.moba), PuTTY and SecureCRT** | [mRemoteNG fork #563](https://github.com/ray3309/mRemoteNG/issues/563), [k-shell #26](https://github.com/keselyoleren/k-shell/issues/26), [komando #317](https://github.com/sgnd/komando/issues/317), [rmx #25](https://github.com/Mano-Liaoyan/rmx/issues/25), [RemoteTool #26](https://github.com/anneuf/RemoteTool/issues/26) |
| 4 | **MultiExec / broadcast input to many sessions** | [Tabby #9321](https://github.com/Eugeny/tabby/issues/9321), [motty #174](https://github.com/t8y2/motty/issues/174), [Submarine #226](https://github.com/paulm981/Submarine/issues/226) |
| 5 | **SFTP browser that reliably follows the terminal, without extra MFA** | [Submarine #226](https://github.com/paulm981/Submarine/issues/226), [NodeDesk #9](https://github.com/RYLE-307/NodeDesk/issues/9); pain points 1–3 |
| 6 | **Built-in X server, X11 forwarding that works out of the box** | [Netcatty #4415](https://github.com/binaricat/Netcatty/issues/4415), [rmx #23](https://github.com/Mano-Liaoyan/rmx/issues/23), [kero #269](https://github.com/egoist/kero/issues/269) |
| 7 | **SSH tunnel manager with start/stop and a no-shell mode** | [Tabby #11905](https://github.com/Eugeny/tabby/issues/11905) |
| 8 | **RDP/VNC through SSH jump hosts** | [cloudterm #15](https://github.com/BradPerbs/cloudterm/issues/15) |
| 9 | **SFTP through bastions / PAM gateways** | [uniterm #1629](https://github.com/ys-ll/uniterm/issues/1629); MOBA-042 |
| 10 | **Session tree with folders, search and right-click actions ("open terminal here", edit locally)** | [Submarine #226](https://github.com/paulm981/Submarine/issues/226), [Submarine #72](https://github.com/paulm981/Submarine/issues/72) |
| 11 | **Quick-reconnect hotkey** | [sshyard #98](https://github.com/Licoy/sshyard/issues/98) |
| 12 | **Macros / snippets** | [Oxidal #33](https://github.com/sh4den/Oxidal/issues/33); the free edition caps macros at 4 |
| 13 | **Serial console in the same tabbed terminal** | [SuperConnectX #328](https://github.com/SuperStudio/SuperConnectX/issues/328) |
| 14 | **FIDO2 / hardware-key SSH via agent** | [ferry #243](https://github.com/ThienNg65/ferry/issues/243) |

## Implications for MyTerm (inputs to T1.5)

1. One transport per session, with SFTP, monitoring and tunnels as channels on it. One auth broker. A file browser bound to a host and identity (REG-008, REG-026, REG-043).
2. Treat every remote byte and every URL or import as hostile. Ship no unauthenticated listeners. Keep secrets only in the keychain. Use only vetted crypto, verified by known-answer tests (REG-014, REG-025, REG-027…035).
3. Transfers are verified end-to-end, with metadata fidelity tests (REG-003, REG-045).
4. Soak and idle-CPU tests go in CI from the first terminal milestone (REG-037, REG-038).
5. Everything is free with no caps, and the app runs on all three OSes (REG-050, REG-051).
