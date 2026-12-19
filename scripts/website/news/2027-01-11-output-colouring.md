---
title: Output colouring: Standard, Rich and a contrast guard
slug: output-colouring
publish: 2027-01-11
summary: MyTerm colours errors, warnings and state changes in plain terminal output. Two profiles, network syslog severities, and colours that must stay readable.
image: assets/crops/highlight-detail.png
image_alt: Local terminal log with highlighted errors, warnings and state changes.
image_full: assets/shots1120/terminal-highlight-dark.png
image_caption: Output colouring in a local terminal. Synthetic demo data.
---

A lot of what network and systems engineers read all day is uncoloured text: syslog, `show` commands, service logs. MyTerm can colour that output by meaning. The first slice landed on 28 November 2026 ([d0bad0f](https://github.com/smodugno/MyTerm/commit/d0bad0f), on the rule engine in [5391e01](https://github.com/smodugno/MyTerm/commit/5391e01)), and the profiles came the same afternoon.

## What gets coloured, and what doesn't

The switch is Settings > Terminal > Highlight output, on by default. Three rules keep it out of the way:

- Only text the server left in the default colour is touched. If a program colours its own output, its colours win.
- Nothing is drawn in full-screen programs (the alternate screen), so `vim`, `htop` and `less` look as they always do.
- It is a decoration on screen only. Copied text and session logs are unchanged.

## Two profiles

The first version marked too much. On a corpus of 101 sample lines it drew about 160 coloured spans per 100 lines. That turns everything into an alarm. On 28 November the rules were split into profiles ([5662d75](https://github.com/smodugno/MyTerm/commit/5662d75), [27d72c6](https://github.com/smodugno/MyTerm/commit/27d72c6)):

- **Standard** (the default): errors, warnings, state changes to up or established, and quiet timestamps. 59 spans per 100 lines on the same corpus.
- **Rich** (Settings > Terminal > Rich colouring): adds IPv4 and IPv6 addresses, MAC addresses, interface names such as `Gi0/1`, `eth0` or `ae1.100`, URLs and generic success words. 150 spans per 100 lines.

Routine words stopped being alarms: `idle`, `notice`, `blocked`, `drop`, a bare `down` and `0 errors` are no longer painted red.

For network gear, Cisco and Arista syslog tags of the form `%FACILITY-SEVERITY-MNEMONIC` are read by severity: 0 to 3 are errors, 4 is a warning, 5 to 7 stay plain ([90ccea3](https://github.com/smodugno/MyTerm/commit/90ccea3)). The trigger was `%LINK-3-UPDOWN` showing up uncoloured on screen.

## The contrast guard

The colours are not fixed. Each meaning (error, warning, success, address, interface, URL) maps to one of the terminal scheme's own ANSI colours, so a custom scheme stays consistent. Before a colour is used it has to reach 4.5:1 contrast against the background. If it doesn't, the normal and bright variants are swapped, and if neither passes, nothing is drawn. Muted text such as timestamps is derived from the foreground and background at 5:1 or more, instead of using ANSI colour 8, which is often too dark. The resolved colours are cached per palette, so a frame doesn't compute anything new.

## Not done yet

As of 28 November 2026: loading your own rules file in the app, a per-session or per-folder switch, rule sets for Junos, FortiOS, PAN-OS and Check Point, and a frame-time benchmark. All are open items under TERM-015 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
