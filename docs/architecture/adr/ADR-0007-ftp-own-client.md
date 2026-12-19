# ADR-0007: FTP/FTPS is our own small tokio + rustls client, not `suppaftp`

Status: accepted (2026-11-28). Context: design review FTP_COMMANDER_R1 (B1-B4, M6, M7, m1-m4,
Q2, Q5, Q6). Feature: PROTO-006.

## Context
R1 Q5 allows `suppaftp` only if all of these hold: (1) the PASV address can be forced to the control peer (B3),
(2) data-channel TLS session reuse works, (3) `PROT P` cannot be skipped, (4) listings come as a bounded stream,
(5) no `native-tls`/`openssl-sys`, (6) binary-size delta recorded. It also says that the command builder and the
MLSD/LIST parsers are ours either way (B1, B2, M6).

No `suppaftp` spike was built. What follows about it is from reading its public API at version 13 (`cargo info`), not
from a test: commands are formatted from `&str` arguments inside the crate (so B1's single checked builder would have
to wrap every call, and raw-byte names of M6 cannot be expressed at all), listings are returned as `Vec<String>`
(lossy names, whole listing in memory), and its TLS integration differs per feature flag.

## Decision
`crates/ftp` (`MyTerm-ftp`) is an own client on `tokio` + `tokio-rustls`, about 1.5 kLoC without tests:
- **One command builder** (`command::Line::build`) is the only way to make a control line; the control socket is a
  private field of `control::Control`, whose `send` is its only writer (a source test checks this).
- **TLS**: rustls 0.23 on the **aws-lc-rs** provider already in the lockfile through russh (`ring` stays out),
  `rustls-platform-verifier` for the OS trust store, TLS 1.2 minimum. A thin verifier wrapper applies the per-host:port
  pin and reports an untrusted certificate as a typed error with subject, SANs, validity and SHA-256. One `ClientConfig`
  per session serves the control and every data connection (shared session store, same server name), and the data
  certificate must equal the control certificate.
- `x509-parser` describes certificates for the card only; it never decides trust.
- `rcgen` is a dev-dependency (self-signed and CA certificates for the in-process TLS tests).

## Consequences
- We own the protocol edge cases (reply parsing, PASV/EPSV, the 1xx/2xx sequence, TLS on data connections). They are
  covered by unit tests and an in-process mock server; real servers (vsftpd `require_ssl_reuse=YES`, ProFTPD,
  pure-ftpd, a Windows/IIS-style server: R1 §6 fixture matrix) are **not verified yet**.
- New crates in the graph: rustls, tokio-rustls, rustls-webpki, rustls-platform-verifier (+ rustls-native-certs,
  openssl-probe, webpki-root-certs on Linux; jni on Android, not built), x509-parser (+ asn1-rs, der-parser, nom 7,
  oid-registry). All MIT/Apache-2.0/ISC/CDLA-Permissive-2.0; `cargo deny check` passes. No `native-tls`/`openssl-sys`.
- Binary-size delta: not measured (the crate is not linked into the app yet); to be recorded when the app wiring lands.
- Revisit if a maintained crate appears that takes raw-byte arguments, exposes a streaming listing and lets the caller
  choose the data address.
