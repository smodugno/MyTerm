---
title: Split panes, multi-input and one identity strip per pane
slug: split-panes-and-identity-strips
publish: 2026-12-28
summary: Up to nine panes per tab on one SSH connection, typing into all of them at once without touching production by accident, and a strip on every pane.
image: assets/crops/split-detail.png
image_alt: Two local zsh panes side by side, each with its own identity strip.
image_full: assets/shots1120/terminal-split-dark.png
image_caption: Two panes in one tab, each with its own identity strip. Synthetic demo data.
---

Split panes landed in MyTerm on 27 November 2026 ([05543fd](https://github.com/smodugno/MyTerm/commit/05543fd)), and the way each pane shows its identity was reworked on 28 November.

## Splitting

A tab holds up to nine panes, laid out in columns, rows or a grid (Change Split Layout switches between them).

| Action | macOS | Windows and Linux |
|---|---|---|
| Split right | ⌘D | Alt+Shift+= |
| Split down | ⌘⇧D | Alt+Shift+- |
| Next / previous pane | ⌘] / ⌘[ | from the command palette |
| Close the focused pane | ⌘W | Ctrl+Shift+W |

You can also click a pane to focus it. On SSH tabs a split reuses the tab's connection, so the new pane opens a shell without a second sign-in. This was checked against a lab VM with three panes.

Closing a single live pane in a split asks first, like closing a tab with live sessions does.

## Multi-input

Multi-input (⌘⌥I on macOS, Ctrl+Shift+I on Windows and Linux) types into every pane of the tab at once: keys, input-method text and confirmed pastes. Every pane that takes part gets an outline and a MULTI-INPUT badge, and a persistent strip says how many panes are included and has a Stop button.

Production panes are left out by default. You include them with a deliberate second click, and a separate ring shows which panes take part, so it can't be confused with keyboard focus ([cd56c0b](https://github.com/smodugno/MyTerm/commit/cd56c0b)). Multi-input also has its own colour now instead of the staging amber, so "typing into many panes" and "this is staging" no longer look alike.

## One strip per pane

On 28 November every pane's identity strip started with its own environment plate and band ([c281596](https://github.com/smodugno/MyTerm/commit/c281596)). A tab can hold a staging pane and a production pane side by side. The tab shows the most severe of them, and the status bar follows the focused pane. The focused pane is marked with an accent line instead of a box around the whole pane ([f8488b5](https://github.com/smodugno/MyTerm/commit/f8488b5)). The Files dock and the Commander take their environment from their own pane, not from the tab ([01089ff](https://github.com/smodugno/MyTerm/commit/01089ff)).

While checking this, a real bug turned up: with a long home directory path, the fallback for the OpenSSH control socket in the macOS temporary folder was longer than the 104-byte socket path limit, and ssh failed with "ControlPath too long". MyTerm now tries candidate paths until one fits, with an ownership-checked `/tmp` last.

## Not done yet

As of 28 November 2026, splits are flat: there are no nested split trees, no moving focus by direction, no resizing by drag, and layouts are not saved and restored. These are listed under TERM-004 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
