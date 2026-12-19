---
title: An FTP and FTPS client that never downgrades
slug: ftp-and-ftps
publish: 2027-02-22
summary: MyTerm's own FTP/FTPS engine: TLS required unless you ask for plain FTP, no command injection through file names, and honest verification levels.
---

FTP is old, but plenty of appliances, hosting panels and file drops still speak it. On 28 November 2026 MyTerm got its own FTP and FTPS client, written on tokio and rustls instead of an existing FTP library. The reasons are in [ADR-0007](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0007-ftp-own-client.md).

First, the status. **As of 28 November 2026 this is an engine, not a feature you can click.** It sits behind the same transfer engine as SFTP, but there is no FTP session in the app yet.

## The protocol core

The core landed in [d51e6f4](https://github.com/smodugno/MyTerm/commit/d51e6f4), with 33 unit tests and 16 tests against an in-process mock FTP/FTPS server.

- **Explicit FTPS with no way down.** AUTH TLS, then PBSZ 0 and PROT P, are mandatory. If the server refuses TLS, the connection closes before the password is sent. Plain FTP exists only as an explicit "unencrypted" mode.
- **Certificates checked by the OS.** A self-signed certificate is shown with its subject, names, validity and SHA-256, so you can trust it for that one host and port. A changed certificate is a hard stop. Data connections reuse the control connection's TLS session and must present the same certificate.
- **No injection through names.** A file name with a line break is refused instead of becoming a second command, and LIST never takes a path argument.
- **No trusting the server's address.** EPSV comes first. In a PASV reply, the address is ignored in favour of the server you actually connected to.
- Passwords never appear in errors or logs, and non-UTF-8 file names are kept byte for byte.

## Honest verification

The FTP back end ([0f61028](https://github.com/smodugno/MyTerm/commit/0f61028)) uses the same temporary files, conflict questions and folder copy as SFTP. FTP can promise less than SFTP, and the engine says so instead of pretending:

- an upload is "checked by name", because FTP has no open file handles to check against;
- it is "SHA-256 verified" only on servers that offer `HASH SHA-256` or `XSHA256`, never MD5 or CRC; otherwise it is "size verified";
- on a server that can't rename files at all, an upload stops before writing anything and asks before it writes the file in place. It never does that by itself.

## Public servers

The same day, a read-only probe ran an anonymous login, a listing, SIZE, MDTM and a small download against public mirrors ([925704f](https://github.com/smodugno/MyTerm/commit/925704f); results in [FTP_INTEROP_2026-11-28.md](https://github.com/smodugno/MyTerm/blob/f9b76f6e4d3b69458f12ea57a6480626d7d6d765/docs/testing/FTP_INTEROP_2026-11-28.md)). Explicit FTPS worked end to end on one server with TLS 1.3 on both connections. Plain FTP worked on four servers, with both MLSD and old-style LIST listings. Servers without TLS were left before the password. One server sends a handshake failure to every client; the error message now says that the server ended the handshake and that no password was sent.

One follow-up from that run became a fix ([3d75aac](https://github.com/smodugno/MyTerm/commit/3d75aac)). A dead first address, such as IPv6 that silently drops packets, used to cost the full 15-second timeout. Connection attempts now start 250 ms apart, in the style of RFC 8305, and the first to connect wins.

## Not done yet

Still open: the FTP session in the app, uploads tested on real servers (public mirrors are read-only, so test containers are planned), and checks on Windows and Linux. Status: PROTO-006 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
