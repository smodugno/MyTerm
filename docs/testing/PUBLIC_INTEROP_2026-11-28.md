# Public interop: telnet, SSH transport, network tools (2026-11-28)

The owner approved testing our own protocol clients against public services that are meant for anonymous use, as was
done for FTP (`FTP_INTEROP_2026-11-28.md`). Every run here was **light and read-only**: one connection per server and
mode, no log-in, no account, no password (not even published demo passwords), no channel opened over SSH, no ranges
scanned. RDP and VNC were **not** tested: there are no legitimate public test servers, and open ones belong to someone.
`terminal.shop` and similar commercial SSH apps were not contacted.

All runs were from the macOS dev host over IPv4. Server software is named only where the server announces it.

Tools (read-only examples next to each crate):

```bash
cargo run -p MyTerm-telnet   --example telnet_probe   -- <host> [port] [seconds] [--newline]
cargo run -p MyTerm-ssh      --example ssh_probe      -- <host> <port> <user> --key <throwaway key> \
                                                          [--keys <ssh-keyscan file>] [--modes first-use,pinned,pinned-hashed,wrong-pin]
cargo run -p MyTerm-nettools --example nettools_probe -- ports|dns|ping|trace <host> [ports|count]
```

## Telnet (`crates/telnet`)

`telnet_probe` runs our real client (`connect`, `Reader`, `Writer`, `Control`) through a loopback tap that records
every byte both ways. It prints the negotiation in order, flags any client message repeated more than twice (a loop),
and checks that the display stream our `Reader` produced is **byte-identical** to an independent RFC 854 decode of the
tapped server bytes (commands removed, IAC IAC un-doubled, CR NUL padding dropped). Nothing was typed; one run sent a
single Enter. Read time 6-8 s per server.

Our opening offers are always `WILL TTYPE, WILL NAWS, DO SGA, DO ECHO`.

| Server | What the server negotiated, and what we answered | Result |
|---|---|---|
| telehack.com 23 | WILL SGA, WILL ECHO (accept our DOs: no reply, correct); DO TTYPE, DO NAWS (accept our WILLs; we send NAWS 80x24); DO ENVIRON, DO NEW-ENVIRON → WONT; DO BINARY → WILL BINARY; SB TTYPE SEND → IS `xterm-256color` | **OK**: 1,197 wire bytes, 1,170 display bytes = reference, valid UTF-8, no loops, remote echo on. A second run sent one Enter (Writer path): same result |
| freechess.org 5000 | DONT TTYPE, DONT NAWS, WONT SGA in answer to our offers (no reply from us: correct per RFC 1143); never answers our DO ECHO | **OK**: 1,480 display bytes = reference; remote echo off (the server never agreed to ECHO) |
| nethack.alt.org 23 | WILL AUTHENTICATION, WILL ENCRYPT → DONT; DO TSPEED, XDISPLOC, NEW-ENVIRON, ENVIRON → WONT; DO NAWS → NAWS 80x24; WILL SGA, WILL ECHO; TTYPE SEND → IS; DO ECHO, DO LINEMODE, DO LFLOW, DO TIMING-MARK → WONT; WILL STATUS → DONT; DO BINARY → WILL BINARY | **OK**: the richest negotiation seen. 1,010 display bytes (95 ESC sequences, full-screen menu) = reference, no loops |
| towel.blinkenlights.nl 23 | Nothing: the server ignores all negotiation and streams an ASCII animation | **OK**: 994 display bytes = reference |
| aardmud.org 23 | MUD extensions WILL MCCP2, MCCP1, ATCP, GMCP and option 102 → DONT (so no compressed stream arrives); DO 102 → WONT; DO TTYPE (completes our offer silently); DO NAWS → NAWS 80x24 | **OK**: 1,839 display bytes = reference, no compression garbage |
| bbs.fozztexx.com 23 | WILL SGA, WILL ECHO; **SB TTYPE SEND before its DO TTYPE**; DO NAWS → NAWS; WILL BINARY → DO, DO BINARY → WILL; DO TSPEED, DO 23 (SEND-LOCATION) → WONT, which the server acknowledges with DONT | **Bug found and fixed** (below). After the fix: TTYPE answered at once, 709 display bytes = reference, no loops |

**Bug: TTYPE SEND before DO TTYPE was dropped.** The BBS sends `SB TTYPE SEND` before it answers our `WILL TTYPE` with
`DO TTYPE`. Our engine answered SEND only once TTYPE was agreed, so the request was ignored and the server never learnt
the terminal type. Since we offered the option ourselves, the request is an acceptance; the engine now answers SEND while
our own WILL TTYPE is pending too (BSD telnet behaves the same way). An unsolicited SEND (we never offered TTYPE) and a
SEND after the server refused our offer are still ignored. Regression test:
`protocol::tests::ttype_send_before_do_is_answered_when_we_offered_ttype` (fails on the old code). Re-run against the
BBS: `SB TTYPE IS "xterm-256color"` now goes out right after the SEND.

## SSH transport (`crates/ssh`, built-in engine on russh)

`ssh_probe` connects with the engine's public API only. Agent, password and keyboard-interactive are switched off; the
only credential ever offered is a freshly generated ed25519 key that is registered nowhere (`ssh-keygen`, scratch
directory, deleted with it). Any secret prompt would be answered Cancel; none happened (`secret prompts: 0` in every
run). known_hosts was always a temporary file, checked to be unchanged after each run; `~/.ssh` was never read or
written. No channel (shell, exec, SFTP) was opened.

Modes, one connection each:
- **first-use**: empty known_hosts. The connection goes through a loopback tap that keeps both cleartext KEXINIT
  packets, so offered and negotiated algorithms can be shown although authentication fails (the engine reports its own
  negotiated names only after a successful sign-in; see follow-ups). Negotiated values in this mode are **computed from
  the two KEXINITs** with the RFC 4253 §7.1 rule, not read from the engine. The unknown host key is answered "connect once".
- **pinned**: known_hosts holds the `ssh-keyscan` lines (RSA, ECDSA, ed25519, plain host name). Expected: no prompt.
- **pinned-hashed**: one hashed entry for the ed25519 key, written by `KnownHosts::add`. Expected: no prompt.
- **wrong-pin**: a different ed25519 key pinned for the host. Expected: refused as changed, before authentication.

Published fingerprints: GitHub's from `api.github.com/meta` (`ssh_key_fingerprints`), GitLab's from the "SSH host keys
fingerprints" table on docs.gitlab.com. Rebex and ssh-chat publish none that we found.

| Server | Result |
|---|---|
| github.com 22, user `git` | **OK.** Server ident `SSH-2.0-9f8779a8`. Negotiated (computed): kex `mlkem768x25519-sha256`, host key `ssh-ed25519`, cipher `chacha20-poly1305@openssh.com` both ways (MAC implicit), no compression; strict KEX on both sides. Host-key prompt fingerprint `SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU` = GitHub's published ED25519 (the ECDSA and RSA keys from ssh-keyscan also match the published values). Auth: `none` answered with `publickey` only; the throwaway key was refused; error `authentication failed (tried: key throwaway_ed25519; server accepts: publickey)`, category `auth`, ~0.8 s. pinned and pinned-hashed: no prompt, authentication reached (key Known), same clean refusal. wrong-pin: `HOST KEY CHANGED (expected …QPqmt9…, server presented …+DiY3w…)`, category `host-key`, refused before the Authenticating phase |
| gitlab.com 22, user `git` | **OK.** Ident `SSH-2.0-GitLab-SSHD`. Negotiated (computed): `mlkem768x25519-sha256`, `ssh-ed25519`, `chacha20-poly1305` (the server lists aes128-gcm first; the client's order decides), strict KEX on both sides. Fingerprint `SHA256:eUXGGm1YGsMAS7vkcx6JOJdOGHPem5gQp4taiCfCLB8` = GitLab's published ED25519 (ECDSA and RSA match too). Auth: `publickey` only, throwaway key refused cleanly. pinned: no prompt. wrong-pin: refused as changed before authentication. (The server also offers `ssh-dss`, `ssh-rsa`, `hmac-sha1` and `diffie-hellman-group14-sha1`; we offer none of them) |
| test.rebex.net 22, user `demo` | **OK.** Ident `SSH-2.0-RebexSSH_8.0.9742`. The server offers post-quantum hybrids (`mlkem768nistp256-sha256`, `mlkem1024nistp384-sha384`) and ML-DSA host keys that we don't offer; negotiated (computed) `mlkem768x25519-sha256`, `ssh-ed25519`, `chacha20-poly1305`, strict KEX, `ext-info-s`. The pre-auth banner arrived as a `Notice::Banner` (77 bytes, sanitised). For `demo` the server accepts only `password, keyboard-interactive`, so no key was offered and nothing was sent: `authentication failed (tried: nothing usable; server accepts: password, keyboard-interactive)`. Fingerprint `SHA256:d7Te2DHmvBNSWJNBWik2KbDTjmWtYHe2bvXTMM9lVg4` matches ssh-keyscan; **not verified** against a published value (none found). pinned: no prompt |
| chat.shazow.net 22 (ssh-chat), user `MyTerm-probe` | **OK, full sign-in.** ssh-chat accepts any public key, so the throwaway key authenticated (`publickey`, host key AcceptedFirstUse, ~1.4 s). Disconnected right after, with no channel opened (so no chat session). Ident `SSH-2.0-Go ssh-chat`. Engine's own `Negotiated`: `curve25519-sha256@libssh.org`, `ssh-ed25519`, `chacha20-poly1305@openssh.com`, identical to the computed values. **Bug found and fixed** (below). The server offers no strict KEX. Fingerprint `SHA256:yoqMXkCysMTBsvhu2yRoMUl+EmZKlvkN+ZKmL3115xU`, not verified (none published) |

**Bug: the reported MAC was wrong for AEAD ciphers.** On the ssh-chat sign-in the engine reported
`mac: "hmac-sha2-256-etm@openssh.com"` next to `chacha20-poly1305@openssh.com`. That HMAC is negotiated but never used:
chacha20-poly1305 and AES-GCM carry their own integrity, and `ssh -v` prints `MAC: <implicit>` for them. The identity
strip and diagnostics would have shown an algorithm that wasn't protecting anything. `Negotiated::mac` is now
`MyTerm_ssh::IMPLICIT_MAC` (`<implicit>`) for those ciphers and the real MAC name otherwise. Regression tests:
`client::tests::aead_ciphers_report_an_implicit_mac` and `in_process::negotiated_names_report_the_mac_actually_in_use`
(in-process server; with only `aes256-ctr` offered the MAC is named; the in-process test fails on the old code). Re-run
against ssh-chat: `mac: "<implicit>"`.

## Network tools (`crates/nettools`)

`nettools_probe` calls the same public functions as the Network tools tab and prints every event.

| Run | Result |
|---|---|
| Port check github.com `443,22,81` | **OK**: 443 Open (5.2 ms), 22 Open (8.5 ms), 81 Filtered after the 3.0 s timeout; `Finished(Done)` at 3.0 s |
| Port check scanme.nmap.org `22,80,81,9929` (a host the Nmap project provides for exactly this) | **OK**: note "has IPv4 and IPv6 addresses; checking <IPv4>"; 22, 80, 9929 Open (~200 ms), 81 **Closed** (reset) |
| DNS github.com | **OK**: one A record, no AAAA, 6 ms |
| DNS `no-such-host.invalid` | **OK**: `Failed("couldn't resolve no-such-host.invalid: …nodename nor servname provided, or not known")` in 15 ms |
| Ping one.one.one.one ×3, github.com ×2 | **OK**: all replies parsed with RTT and TTL; summaries 3/3 and 2/2 |
| Ping 192.0.2.1 ×2 (TEST-NET-1, never answers) | **OK**: two `Lost` events, summary 0/2, `Done` after 4 s |
| Traceroute one.one.one.one | **OK**: 11 hops in 12.1 s, destination reached; two silent hops (`* * *`) parsed as silent; a hop answered by two routers parsed as one hop plus a continuation line. Intermediate addresses are the dev host's own ISP path and are not recorded here |
| Wake-on-LAN | Not run: a LAN broadcast has no public counterpart |

No bugs found.

## What this covers

- Telnet option negotiation against six real server families (a shell-like service, a chess server, dgamelaunch, a
  streaming server with no negotiation, a MUD with compression and GMCP offers, a BBS), including options we refuse
  (AUTHENTICATION, ENCRYPT, LINEMODE, ENVIRON/NEW-ENVIRON, STATUS, LFLOW, TIMING-MARK, MCCP, GMCP, private ones), RFC 1143
  "no reply to an answer" cases on both sides, and a display stream proven free of protocol bytes on every server.
- SSH: our KEXINIT against four server implementations (GitHub's, GitLab-SSHD, Rebex, Go x/crypto in ssh-chat), the
  `none` method listing, the host-key first-use prompt, Known via plain and hashed entries, the changed-key hard stop
  before any authentication, a clean refusal message for publickey-only and password-only servers, one complete
  publickey sign-in and disconnect, banner delivery, and that connecting never writes known_hosts.
- Network tools: open, closed and filtered ports; a resolver success and failure; ping with replies and with total
  loss; traceroute with silent and multi-router hops.

## What this does not cover

- Telnet against real network devices (Cisco/Juniper/console servers): not verified; these are hobby services. LINEMODE
  is refused, so line-mode-only servers are untested.
- SSH password and keyboard-interactive on a real server (by rule: no password, not even demo ones), SFTP, exec, shells,
  port forwards and jump hosts over the internet; RSA and ECDSA host keys on the wire (every server chose ed25519);
  IPv6 (first-use mode used IPv4; the other modes used the engine's own resolution, family not recorded).
- RDP and VNC (out of scope, see above).
- Windows and Linux hosts: everything above ran on macOS only.

## Follow-ups seen

1. **Negotiated names on failure.** `HopInfo::negotiated` exists only after a successful sign-in. When authentication
   fails, which is when a user most wants diagnostics, the algorithms are lost (the probe needed a tap to see them). A
   `Notice` after key exchange, or the names in `Error::AuthFailed`, would fix that; it changes the public enum, so it is
   left for the SSH engine owner.
2. **No strict KEX (Terrapin, CVE-2023-48795).** The ssh-chat server negotiates chacha20-poly1305 without strict KEX,
   the combination Terrapin targets. The engine cannot fix a server, but the identity strip could say so.
3. **One key per host in `KnownHosts::add`.** Pinning GitHub's three published keys through `add` fails after the first
   ("the host is not unknown"), by design: a different key type for a known host is treated as Changed. Pasting the
   published lines works. Learning further key types needs OpenSSH's `hostkeys-00@openssh.com` (UpdateHostKeys) or an
   explicit "add another key type" flow.
4. FICS never answers our `DO ECHO`; the option simply stays pending. Harmless, noted only.
5. The probe examples are named `telnet_probe`, `ssh_probe` and `nettools_probe`: examples with the same name in
   several crates collide in `target/debug/examples` (cargo warns that this may become an error).
6. An early version of the telnet probe's own tap hung on a socket read after shutting the server side down; the
   client's `Reader` had already returned by then. The tap now polls a stop flag. Cause not identified; noted in case it
   shows up in the app's reader thread.
