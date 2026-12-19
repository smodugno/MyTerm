---
title: Testing Telnet, SSH and network tools against public servers
slug: public-interop-telnet-ssh-tools
publish: 2027-02-15
summary: Six Telnet services, four SSH implementations and the network tools, tested read-only on 28 November 2026. Two real bugs found and fixed.
---

Tests against your own code only prove that your code agrees with itself. On 28 November 2026 MyTerm's Telnet client, built-in SSH engine and network tools were run against public services that are meant for anonymous use. The full write-up is in [PUBLIC_INTEROP_2026-11-28.md](https://github.com/smodugno/MyTerm/blob/f9b76f6e4d3b69458f12ea57a6480626d7d6d765/docs/testing/PUBLIC_INTEROP_2026-11-28.md).

## The rules

Every run was light and read-only: one connection per server and mode, no account, no password (not even published demo passwords), no SSH channel opened, and no ranges scanned. RDP and VNC were left out on purpose, because there are no legitimate public test servers for them.

## Telnet: six servers, one bug

A probe ran the real client through a tap that records every byte in both directions. It then checked that the text MyTerm displays is byte-identical to an independent decode of what the server sent. The servers were telehack.com, freechess.org, nethack.alt.org, towel.blinkenlights.nl, aardmud.org and a hobby BBS. Between them they offered authentication, encryption, MUD compression, GMCP and line mode, which the client declined. The display stream matched the reference on every server, with no negotiation loops.

**The bug:** the BBS asks for the terminal type before it formally accepts MyTerm's offer to send one. The client only answered once the option was agreed, so the server never learnt it was talking to `xterm-256color`. Since MyTerm made the offer itself, such a request counts as acceptance, which is how BSD telnet behaves too. Fixed in [559f224](https://github.com/smodugno/MyTerm/commit/559f224), with a regression test that fails on the old code.

## SSH: four implementations, one bug

The built-in engine connected to github.com, gitlab.com, test.rebex.net and an ssh-chat server, offering only a freshly generated throwaway key that is registered nowhere. It used a temporary known_hosts file and never read `~/.ssh`. The runs covered first use, a pinned key, a hashed pinned key and a deliberately wrong pin. The host-key fingerprints matched what GitHub and GitLab publish, and on both a wrong pin was refused as "host key changed" before authentication started. On ssh-chat, which accepts any public key, the throwaway key signed in and the engine disconnected straight away without opening a channel.

**The bug:** on the ssh-chat sign-in, the engine reported an HMAC next to `chacha20-poly1305`. That HMAC is negotiated but never used, because AEAD ciphers carry their own integrity check, and `ssh -v` prints `<implicit>` for them. Showing an algorithm that protects nothing is misleading in a security display. Fixed in [035a9d1](https://github.com/smodugno/MyTerm/commit/035a9d1), with tests.

## Network tools

Port checks against github.com and scanme.nmap.org (a host the Nmap project provides for this) showed open, closed and filtered ports correctly. The run also covered DNS success and failure, ping with replies and with total loss, and a traceroute with silent hops and multi-router hops. No bugs were found.

## What this doesn't cover

All runs were from one Mac over IPv4. Telnet was not tested against real network devices, and SSH password sign-in, shells, SFTP and port forwards were not tested over the internet. The write-up also lists follow-ups, such as showing the negotiated algorithms when sign-in fails and warning about servers without strict key exchange.
