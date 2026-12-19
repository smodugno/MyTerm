---
title: Calmer environment colours and a softer Light theme
slug: calmer-colours-and-light-theme
publish: 2027-01-18
summary: Only production keeps its red tag in lists, staging and lab got quieter, and the Light theme lost its pure white, with contrast tests on hover too.
image: assets/crops/hero-hosts-light.png
image_alt: Readable light Hosts detail with search and cards marked PROD and STG.
image_full: assets/shots1120/hosts-light.png
image_caption: The Hosts page in the Light theme. Synthetic demo data.
---

When every row in a list carries a coloured tag, none of them stands out. On 28 November 2026 MyTerm changed how environments look in lists, and softened its Light theme. The colour that matters most, production red, now has less competition.

## Quieter lists

The change landed in [b21e3a0](https://github.com/smodugno/MyTerm/commit/b21e3a0). In the sidebar, the Hosts cards and list view, and the tunnels list:

- **PROD keeps its tinted plate.** It is the only environment that does.
- **Staging and lab are a small coloured square plus a grey label**, right-aligned in one column, so they line up instead of forming a ragged edge.
- **Only PROD cards have the red edge.** Group summaries list production first.
- **A collapsed folder that holds production says "N prod"**, so you can't hide a production host by folding its folder.
- An open session is a small ring instead of a green dot, and cards no longer repeat the connection icon for SSH.

Folders got a filled slate folder icon in the same column as the session icons. Sidebar rows now span the full width, and the address column only appears when the sidebar is at least 320 px wide.

Where safety depends on it, nothing changed: the identity strip, the tab, the palette, confirmations and the session editor header look exactly as before.

## A softer Light theme

The Light theme is about 5 % darker, with no pure white surfaces and borderless cards ([e29c7ae](https://github.com/smodugno/MyTerm/commit/e29c7ae)). The light terminal background moved from `#FCFCFA` to `#F0EFEB`, with seven bright ANSI colours replaced so that they still read on it ([2396081](https://github.com/smodugno/MyTerm/commit/2396081)).

## Contrast is a test, not a promise

MyTerm has had Dark, Light, High contrast and Follow system themes since 27 November ([0e22e30](https://github.com/smodugno/MyTerm/commit/0e22e30)). Colours are roles mapped per theme in one place, and a test checks every theme: 4.5:1 for text (7:1 in high contrast) and 3:1 for control borders.

The new work extended that test to hovered and selected rows, for text, environment marks and plates. It fails on the old Light colours: the staging mark on a hovered row was 2.89:1, below the 3:1 line. It passes on the new ones. The few colour pairs that are exempt are named in the test rather than skipped silently. The terminal's light scheme has its own contrast check, which also pins the new background.

## Not done yet

As of 28 November 2026 the themes feature (APP-002 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)) is in progress: curated accent colours and importing terminal schemes are still planned.
