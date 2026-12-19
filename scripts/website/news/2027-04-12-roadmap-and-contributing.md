---
title: Where MyTerm stands, and how to help
slug: roadmap-and-contributing
publish: 2027-04-12
summary: The last post of the first series: what the feature tracker says, what the roadmap looks like toward 1.0, and the contributions that help most right now.
---

This is the twentieth weekly post. The series started with the Hosts page and went through SSH, files, tunnels, consoles, logging and releases. Each post described what existed when it was written, on 28 November 2026, with the commits behind it. This one steps back.

## Counting honestly

MyTerm tracks every planned feature in one machine-readable file, [docs/features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml), which also drives the feature tables on this site. On 28 November 2026 it listed 200 features:

- 53 partial: they work, but not every acceptance item is met or verified;
- 1 in progress;
- 146 planned;
- **none yet marked implemented or verified.**

That last line is deliberate. In that file, `implemented` means the feature meets its acceptance criteria, and `verified` also needs passing tests on every platform it applies to ([ENGINEERING_RULES.md](https://github.com/smodugno/MyTerm/blob/main/docs/ENGINEERING_RULES.md)). Most of what these posts showed is real and usable, and still partial by that measure. No progress percentage is published beyond these counts.

## The road to 1.0

The [roadmap](https://github.com/smodugno/MyTerm/blob/main/ROADMAP.md) gives the 1.0 scope in one line. It covers a fast GPU terminal and local shells, SSH with jump hosts, agent and MFA, host-identity safety, and SFTP with verified transfers. Then tunnels, serial consoles, 10,000 sessions with import from MobaXterm, PuTTY and OpenSSH, workspaces, logging, highlighting, the command palette, and signed update checks, on macOS, Windows and Linux. Telnet and mosh come after that, then embedded RDP, VNC, X11 and FTP/FTPS in the app, and later the network toolbox and enterprise features such as a policy file and an automation CLI. The roadmap promises no dates, and every tier is free.

The gaps the earlier posts named, such as nested splits, rules files for output colouring, password-manager sign-in, the FTP session in the app, logging Windows shells and code signing, all fall under those milestones.

## How to help

MyTerm is Apache-2.0 and stays free: no paid edition, no accounts, no telemetry. The [contributing guide](https://github.com/smodugno/MyTerm/blob/main/CONTRIBUTING.md) says what helps most at this stage:

1. **Bug reports and real workflows.** How you actually work with 50 tabs and a few thousand hosts is worth more than a feature wish. Use [GitHub Issues](https://github.com/smodugno/MyTerm/issues) or [Discussions](https://github.com/smodugno/MyTerm/discussions).
2. **Testing on Windows and Linux.** Most "not verified" lines in these posts are about those two systems. A run of a preview build on a clean machine, written up, closes real gaps.
3. **Reading the design documents** in `docs/` and pointing out what is wrong.
4. **Code**, signed off under the [Developer Certificate of Origin](https://developercertificate.org/), in a conventional-commit pull request with CI green on all three systems.

Two rules matter in every contribution. Never include real hostnames, addresses, credentials or customer output: use synthetic data, as every screenshot in these posts does. And don't claim a test, platform or benchmark result you didn't run. To build MyTerm yourself, see the [build guide](https://github.com/smodugno/MyTerm/blob/main/docs/BUILD_GUIDE.md). Security problems go through the [security policy](https://github.com/smodugno/MyTerm/blob/main/SECURITY.md), not a public issue.

Thanks for reading. News continues in the [Atom feed](/news.xml), and the full development log is on the [news page](/news).
