# FTP/FTPS interop: public anonymous servers (2026-11-28)

The owner approved testing the `crates/ftp` client against public FTP servers. Every run was **read-only**: an anonymous login, FEAT, PWD, a listing, SIZE and MDTM, and a download under 8 MiB checked against SIZE. Nothing was uploaded and no account credentials were used. The tool is `crates/ftp/examples/probe.rs`:

```bash
cargo run -p MyTerm-ftp --example probe -- <host> <tls|plain> <dir> [file-in-dir]
```

All runs were from macOS (dev host) over IPv4. Server software is inferred from the banner and behaviour only.

| Server | Mode | Result |
|---|---|---|
| ftp.icm.edu.pl | explicit FTPS | **OK**: TLS 1.3 control and data, LIST fallback (no MLSD), 71 entries parsed, 0 unrecognised; RETR 549 B = SIZE, `tls_clean_close=true`; session still usable afterwards |
| ftp.funet.fi | plain | **OK**: MLSD with exact times and links, UTF8 on, MFMT advertised; RETR 14,891 B = SIZE |
| ftp.funet.fi | explicit FTPS | Refused as designed: `500 This security scheme is not implemented`; the connection closed before the password, with no fallback to plain |
| ftp.gnu.org | plain | **OK** 7 of 8 runs: LIST fallback, 45 entries (1992–2022 dates, year and time forms), raw (non-UTF8) encoding; RETR 488 B = SIZE. One first run hit the 60 s data idle timeout on RETR and reported it cleanly; it did not recur in 7 reruns, and curl never failed, so the cause is unknown |
| ftp.gnu.org | explicit FTPS | Refused as designed: the server answers AUTH TLS with 530, so no password was sent |
| ftp.sunet.se | explicit FTPS | Same: AUTH TLS answered with 530, no password sent |
| ftp.osuosl.org | plain | **OK**: LIST, UTF8 |
| ftp.lip6.fr | plain | **OK**: MLSD, raw encoding |
| ftp.rediris.es | explicit FTPS | The server accepts AUTH TLS (234) and then sends a `handshake_failure` alert to every client (curl/OpenSSL fails the same way): a server-side fault. The client message now says the server ended the handshake and that no password was sent (it used to say only "received fatal alert: HandshakeFailure") |
| speedtest.tele2.net | — | Unreachable (curl too); not a client result |

## What this covers

- Explicit FTPS end to end on a real server: AUTH TLS, PBSZ/PROT P, a TLS 1.3 data connection on the control session's config, certificate equality, platform trust, clean close.
- Refusal paths: a server without TLS (500 or 530 to AUTH TLS) closes the connection before PASS, with no downgrade.
- Listings: MLSD (exact times, links) and LIST fallback (UNIX format; both the year and the time forms of the date) on three server families. No unrecognised lines.
- Size-checked downloads, and the session staying usable after a transfer.

## What this does not cover

- Uploads, rename, delete and mkdir on real servers. Public anonymous servers are read-only; these need the planned vsftpd/ProFTPD/pure-ftpd containers in Linux CI (features.toml PROTO-006 acc 9).
- vsftpd with `require_ssl_reuse=YES` on a real server. The mock covers it; none of the public FTPS servers found requires it, as far as we can tell.
- IIS or other Windows-style LIST formats; IPv6 data connections; Windows and Linux hosts.

## Follow-ups seen

- `connect_tcp` tries addresses one after another with a 15 s timeout each. A host whose IPv6 address silently drops packets would cost 15 s before IPv4 is tried. Worth a Happy-Eyeballs-style staggered connect (RFC 8305), shared with SSH.
- A LIST-fallback listing leaves the server's working directory changed (expected: CWD + bare LIST, FTP_COMMANDER_R1 B2). All client paths are absolute, so this is harmless, but it should stay that way.
