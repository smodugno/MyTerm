---
title: The website, and accessibility in the app and on the site
slug: website-and-accessibility
publish: 2027-04-05
summary: How MyTerm.org is built (static, strict CSP, opt-out Google Analytics) and what MyTerm does for keyboard users and contrast today, including what isn't done.
image: assets/crops/hosts-theme-high-contrast.png
image_alt: High contrast theme host cards with environment tags.
image_full: assets/shots1120/hosts-high-contrast.png
image_caption: Host cards in the High contrast theme. Synthetic demo data.
---

This site went up on 28 November 2026 ([b10c857](https://github.com/smodugno/MyTerm/commit/b10c857)). It follows the same rules as the app: nothing hidden, and nothing claimed that isn't in the repository.

## How the site is built

The site is plain HTML and CSS, served by Cloudflare Pages, with a few small scripts of our own: one fills the download buttons from the GitHub Releases API, one opens screenshots in a viewer, and one loads Google Analytics. There are no web fonts and no frameworks. Google Tag Manager and Google Analytics count visits on every page, with cookies, unless you opt out on the [privacy page](/privacy#analytics) or your browser sends Global Privacy Control; advertising features are off. The only other request to another site is the release list from `api.github.com` on the Download and Releases pages. The response headers set a strict Content Security Policy (`default-src 'none'`; scripts, styles and images from this site plus Google's tag and analytics scripts, and no inline scripts). The privacy page says exactly that.

A few rules keep it honest ([680e9db](https://github.com/smodugno/MyTerm/commit/680e9db)):

- One sentence describes the release state everywhere. On 28 November that was "there is no signed release yet"; since 3 December it names the first release candidate and says which builds are signed. Preview builds are labelled as test builds, never as downloads of a release.
- The feature tables come from `docs/features.toml`, and the changelog from `CHANGELOG.md`.
- Pages carry a dated "Last updated" line.
- The development log is generated from the git history, with a link to every commit.

## Accessibility on the site

The redesign on 28 November ([64b9ce2](https://github.com/smodugno/MyTerm/commit/64b9ce2)) made the screenshots readable. Full windows are shown at 1:1 and detail crops at natural size, and every image opens in a viewer you can work with the keyboard. Without JavaScript it is still a plain link to the PNG. Body text is 17 px with lines of about 68 characters. There is a skip link, the light theme matches the dark one, the mobile menu is a native disclosure element, and nothing scrolls sideways at 375 px wide. Footer links have 24 px targets, and things that can't be used are plain text instead of fake buttons.

## Accessibility in the app

- **Keyboard first.** Since 27 November, Tab and Shift+Tab move between buttons, tabs, host cards and menu rows, with a visible focus ring, and Enter or Space press the focused control ([32aad5e](https://github.com/smodugno/MyTerm/commit/32aad5e)). Text fields show the ring only when focus arrived by keyboard, so a click doesn't leave a stray ring.
- **Contrast is tested.** Every theme is checked by a test: 4.5:1 for text, 7:1 in High contrast, and 3:1 for control borders ([0e22e30](https://github.com/smodugno/MyTerm/commit/0e22e30)). Since 28 November the test also covers hovered and selected rows ([e29c7ae](https://github.com/smodugno/MyTerm/commit/e29c7ae)).
- **A type floor.** The 10 px text is gone: tags and keycaps are at least 11 px (12 px on Windows), and hints and captions 12 px ([ea245c4](https://github.com/smodugno/MyTerm/commit/ea245c4)).
- **Words, not only colour.** PROD, Telnet "not encrypted", LOG FAILED and "Connect to PROD" are spelled out, so they don't depend on telling red from green.

## Not done yet

As of 28 November 2026, screen-reader support for terminal output is **planned** (TERM-013 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)) and has not been tested with VoiceOver, NVDA or Orca. Reduced-motion handling and the curated accent colours are open too. If you rely on assistive technology, a report of what fails for you is one of the most useful contributions you can make.
