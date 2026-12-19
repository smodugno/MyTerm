# MyTerm design research: reference sources

Card T3.0 · version 1.0

**Access date.** Every external source below was accessed on **2026-11-27**. All sources are the versions current on that date.

**Status codes.**
- **R**: read in full or in relevant part.
- **J**: read through the publisher's own JSON data endpoint. Used for Apple HIG pages, whose HTML renders with JavaScript. The endpoint pattern is `https://developer.apple.com/tutorials/data/design/human-interface-guidelines/<page>.json`.
- **S**: seen only as a search-result summary or issue title. Claims based on S sources are marked *(summary)* in the documents.
- **F**: the fetch failed (the reason is given). Only claims corroborated elsewhere are used.

**Usage rules.** Patterns only. Everything is paraphrased, with at most one short quote per source. Nothing here was copied as branding, assets or layout.

## Internal sources (repository)
- `docs/design/UI_SPEC.md` v1.1
- Card T3.0 (M03 design system) and the owner's UI/UX mandate
- Design reviews UI_REVIEW_R1, UI_REVIEW_R2, UPDATE_REVIEW_R1, MANDATE_REVIEW_R1
- M01 defect database (in progress, parallel): `docs/research/USER_PAIN_POINTS.md`

## Platform guidelines
### Apple Human Interface Guidelines
| URL | Status |
|---|---|
| https://developer.apple.com/design/human-interface-guidelines/ | R (index) |
| https://developer.apple.com/design/human-interface-guidelines/the-menu-bar | J |
| https://developer.apple.com/design/human-interface-guidelines/keyboards | J |
| https://developer.apple.com/design/human-interface-guidelines/windows | J |
| https://developer.apple.com/design/human-interface-guidelines/toolbars | J (updated 2025-12-16) |
| https://developer.apple.com/design/human-interface-guidelines/sidebars | J |
| https://developer.apple.com/design/human-interface-guidelines/materials | J |
| https://developer.apple.com/design/human-interface-guidelines/typography | J |
| https://developer.apple.com/design/human-interface-guidelines/accessibility | J |
| https://developer.apple.com/design/human-interface-guidelines/motion | J (a second attempt returned only the title) |
| https://developer.apple.com/design/human-interface-guidelines/dark-mode | J |
| https://developer.apple.com/design/human-interface-guidelines/notifications | J |
| https://developer.apple.com/design/human-interface-guidelines/designing-for-macos | J (touch guidance added 2026-10-28) |
| https://developer.apple.com/design/human-interface-guidelines/images | J |
| https://developer.apple.com/design/human-interface-guidelines/focus-and-selection | J |
| https://developer.apple.com/documentation/appkit/passing-control-from-one-app-to-another-with-cooperative-activation | F (title only) |

### Microsoft Fluent 2 and Windows app design
| URL | Status |
|---|---|
| https://fluent2.microsoft.design/ (accessibility, typography, motion, layout, material pages) | R |
| https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design | R |
| https://learn.microsoft.com/en-us/windows/apps/develop/title-bar | R |
| https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-snap-layout-menu | R |
| https://learn.microsoft.com/en-us/windows/apps/design/style/mica | R |
| https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography | R |
| https://learn.microsoft.com/en-us/windows/apps/design/basics/content-basics | R (redirect from /design/style/spacing) |
| https://learn.microsoft.com/en-us/windows/apps/develop/input/access-keys | R |
| https://learn.microsoft.com/en-us/windows/apps/develop/input/keyboard-accelerators | R |
| https://learn.microsoft.com/en-us/windows/apps/design/accessibility/keyboard-accessibility | R |
| https://learn.microsoft.com/en-us/windows/win32/uxguide/inter-keyboard | R |
| https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes | R |
| https://learn.microsoft.com/en-us/windows/apps/develop/input/text-scaling | R |
| https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/motion | R |
| https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-ux-guidance | R |
| https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows | R |
| https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setforegroundwindow | R |
| https://learn.microsoft.com/en-us/windows/terminal/customize-settings/actions | R |
| https://learn.microsoft.com/en-us/windows/deployment/update/waas-restart | R |
| https://learn.microsoft.com/en-us/windows/apps/design/style/reveal-focus | S |
| https://learn.microsoft.com/en-us/windows/apps/develop/input/guidelines-for-visualfocus | F (404) |

### GNOME HIG and Linux desktop
| URL | Status |
|---|---|
| https://developer.gnome.org/hig/ (index) | R |
| https://developer.gnome.org/hig/patterns/containers/header-bars.html | R |
| https://developer.gnome.org/hig/patterns/controls/menus.html | R |
| https://developer.gnome.org/hig/reference/keyboard.html | R |
| https://developer.gnome.org/hig/guidelines/keyboard.html | R |
| https://developer.gnome.org/hig/guidelines/typography.html | R |
| https://developer.gnome.org/hig/patterns/feedback/notifications.html | R |
| https://developer.gnome.org/hig/patterns/feedback/toasts.html | R |
| https://developer.gnome.org/hig/guidelines/accessibility.html | R |
| https://developer.gnome.org/hig/guidelines/adaptive.html | R |
| https://developer.gnome.org/hig/patterns/containers/utility-panes.html | R |
| https://developer.gnome.org/hig/patterns/containers/windows.html | R |
| https://blogs.gnome.org/shell-dev/?p=3291 | R |
| https://gitlab.gnome.org/GNOME/mutter/-/issues/2342 | F (HTTP 406); S |
| https://discourse.gnome.org/t/proper-way-to-render-window-decorations-on-wayland-for-non-gtk-apps/6734 | S |
| https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html | R |
| https://wayland.app/protocols/fractional-scale-v1 | R |
| https://gitlab.gnome.org/jadahl/libdecor/-/issues/34 | S |
| https://github.com/i3/i3/issues/5953 | S |
| https://gitlab.xfce.org/xfce/thunar/-/issues/1439 | S |

### KDE HIG
| URL | Status |
|---|---|
| https://develop.kde.org/hig/ | R |
| https://develop.kde.org/hig/simple_by_default/ | R |
| https://develop.kde.org/hig/powerful_when_needed/ | R |
| https://develop.kde.org/hig/layout_and_nav/ | R |
| https://develop.kde.org/hig/getting_input/ | R |
| https://develop.kde.org/hig/status_changes/ | R |
| https://develop.kde.org/hig/text_and_labels/ | R |
| https://develop.kde.org/hig/accessibility/ | R |
| https://invent.kde.org/frameworks/kconfig/-/raw/master/src/gui/kstandardshortcut.cpp | R |
| https://bugs.kde.org/show_bug.cgi?id=364689 | S |
| https://docs.kde.org/stable_kf6/en/kwin/kcontrol/windowbehaviour/ | S |

### W3C
| URL | Status |
|---|---|
| https://www.w3.org/TR/WCAG22/ | R (edition 2024-12-12) |
| https://www.w3.org/WAI/standards-guidelines/wcag/new-in-22/ | R |
| https://www.w3.org/TR/wcag2ict-22/ | R (Group Note 2025-12-11) |
| https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html | R |

## Products
### Linear
| URL | Status |
|---|---|
| https://linear.app/now/how-we-redesigned-the-linear-ui | R |
| https://linear.app/now/a-design-reset | R |
| https://linear.app/changelog/2026-03-12-ui-refresh | R |
| https://linear.app/changelog/2019-10-07-contextual-command-menu | R |
| https://linear.app/enablement/guide/navigating-linear | R |
| https://linear.app/blog/linear-liquid-glass | R |
| https://linear.app/method | R |
| https://linear.app/changelog/2021-05-20-improving-performance-for-large-workspaces | S |
| https://g2.com/products/linear | S |
| https://www.producthunt.com/products/linear/reviews?page=0 | S |
| https://dev.to/pickuma/linear-review-project-management-built-for-software-teams-48en | S |

### Raycast
| URL | Status |
|---|---|
| https://manual.raycast.com/action-panel | R |
| https://manual.raycast.com/command-aliases-and-hotkeys | R |
| https://manual.raycast.com/fallback-commands | S |
| https://manual.raycast.com/search-bar | S |
| https://www.raycast.com/changelog/macos-beta | S |
| https://www.raycast.com/changelog/windows/0-40 | S |
| https://www.ifun.de/raycast-veraergert-nutzer-mit-neuem-ki-preismodell-288857/ | R |
| https://www.notebookcheck.net/One-of-the-best-productivity-tools-for-macOS-now-comes-to-Windows-11.1045410.0.html | S |
| https://windowsforum.com/windows-news.4/raycast-on-windows-a-keyboard-first-command-bar-for-faster-workflow.387394/ | S |
| https://windowsreport.com/raycast-for-windows-beta-first-look/ | S |
| https://github.com/raycast/extensions/issues/33706 | R |
| https://github.com/raycast/extensions/issues/26753 | R |

### Ghostty
| URL | Status |
|---|---|
| https://ghostty.org/docs/features | R |
| https://ghostty.org/docs/install/release-notes/1-2-0 | R |
| https://ghostty.org/docs/install/release-notes/1-3-0 | R |
| https://ghostty.org/docs/install/release-notes/1-4-0 | S |
| https://news.ycombinator.com/item?id=50261998 | R (partial) |
| https://github.com/ghostty-org/ghostty/discussions/2351 | R |
| https://github.com/ghostty-org/ghostty/discussions/2354 | R |
| https://github.com/ghostty-org/ghostty/discussions/2549 | R |
| https://github.com/ghostty-org/ghostty/discussions/2563 | R |
| https://github.com/ghostty-org/ghostty/discussions/3488 | R |
| https://github.com/ghostty-org/ghostty/discussions/6916 | R |
| https://github.com/ghostty-org/ghostty/discussions/15281 | R |
| https://github.com/ghostty-org/ghostty/discussions/15302 | R |
| https://github.com/ghostty-org/ghostty/discussions/15314 | R |
| https://github.com/ghostty-org/ghostty/discussions/15367 | R |
| https://github.com/ghostty-org/ghostty/discussions/15370 | R |
| https://github.com/ghostty-org/ghostty/issues/189 | R |
| https://github.com/ghostty-org/ghostty/issues/1847 | R |
| https://github.com/ghostty-org/ghostty/issues/9932 | R |

### Warp
| URL | Status |
|---|---|
| https://github.com/warpdotdev/warp | R (licence AGPL-3.0, about 66k stars, checked via the GitHub API) |
| https://docs.warp.dev/terminal/blocks | R |
| https://docs.warp.dev/terminal/warpify/ssh | R |
| https://docs.warp.dev/support-and-community/privacy-and-security/privacy | R |
| https://www.warp.dev/blog/lifting-login-requirement | R |
| https://github.com/warpdotdev/warp/issues/900, /1736, /1811, /1957, /2155, /2413, /2611, /2808, /3109, /3189, /3398, /3847, /5195, /5552, /8629, /8979, /10516, /11160 | R |
| https://hn.svelte.dev/item/47945823 | S (unverified claims; not used) |

### Termius
| URL | Status |
|---|---|
| https://termius.com/pricing | R |
| https://docs.termius.com/help-center/faq/why-am-i-required-to-create-an-account | R |
| https://docs.termius.com/llms.txt | R |
| https://docs.termius.com/terminal/workspaces.md | R |
| https://docs.termius.com/organize-and-connect-to-hosts/groups-and-tags.md | R |
| https://ca.trustpilot.com/review/termius.com | R |
| G2, Capterra review pages | F (blocked) |

### MobaXterm
| URL | Status |
|---|---|
| https://mobaxterm.mobatek.net/features.html | R |
| https://mobaxterm.mobatek.net/download.html | R |
| https://mobaxterm.mobatek.net/download-home-edition.html | R (changelog) |
| https://alternativeto.net/software/mobaxterm/about/ | R |
| https://superuser.com/questions/1804247/mobaxterm-file-browser-not-following-terminal-after-multiple-ssh-hops | S (title; fetch blocked) |

### VS Code
| URL | Status |
|---|---|
| https://code.visualstudio.com/docs/terminal/advanced | R |
| https://code.visualstudio.com/docs/terminal/shell-integration | R |
| https://code.visualstudio.com/docs/configure/accessibility/accessibility | R |
| https://code.visualstudio.com/docs/configure/custom-layout | R |
| https://github.com/microsoft/vscode/issues/22900, /50836, /85374, /93005, /188757, /192090, /195023, /240848, /246041, /278571, /327358 | R |
| https://github.com/microsoft/vscode/issues/130974, /197497 | S (titles) |
| https://github.com/microsoft/vscode-remote-release/issues/9778, /9961, /11377 | R |
| https://www.theregister.com/2025/09/05/github_copilot_complaints/ | R |
| https://theregister.com/software/2026/05/04/microsoft-fixes-vs-code-after-copilot-credited-human-code/5223936 | S |
| https://www.techspot.com/news/112321-microsoft-made-copilot-co-author-every-vs-code.html | S |

### JetBrains
| URL | Status |
|---|---|
| https://www.jetbrains.com/help/idea/searching-everywhere.html | R |
| https://www.jetbrains.com/help/idea/new-ui.html | R |
| https://www.jetbrains.com/help/idea/ide-viewing-modes.html | R |
| https://www.jetbrains.com/help/ai-assistant/disable-ai-assistant.html | R |
| https://www.jetbrains.com/help/idea/indexing.html | R |
| https://www.jetbrains.com/help/idea/remote-development-overview.html | R |
| https://www.techzine.eu/news/devops/126504/jetbrains-users-struggle-with-transition-to-new-ui/ | R |
| https://intellij-support.jetbrains.com/hc/en-us/community/posts/8872880708370 | F (403); S |

### Obsidian
| URL | Status |
|---|---|
| https://obsidian.md/help/plugins/command-palette | R |
| https://obsidian.md/help/plugins/workspaces | R |
| https://obsidian.md/help/data-storage | R |
| https://obsidian.md/pricing | R |
| https://forum.obsidian.md/t/slow-app-load-time-on-android-clearing-workspace-mobile-json-fixes-it-obsidian-is-trying-to-load-multiple-tabs-which-arent-open/118220 | R |
| https://forum.obsidian.md/t/bug-for-android-the-startup-is-extremely-slow-and-it-takes-more-than-5-minutes/18591 | S |
| https://forum.obsidian.md/t/android-large-vault-slow-to-load-on-with-all-plugins-disabled/90828 | S |
| https://forum.obsidian.md/t/performance-issues-on-iphone-14-pro-with-large-vault-40-000-notes-using-obsidian-sync/98759 | S |
| https://talk.macpowerusers.com/t/wish-obsidian-was-less-memory-intensive/26489 | S |
| https://www.remio.ai/post/obsidian-s-sync-pricing-hike-triggers-community-backlash | S (judged unreliable; not used) |

### Arc
| URL | Status |
|---|---|
| https://arc.net/ | R |
| https://browsercompany.substack.com/p/letter-to-arc-members-2025 | R |
| https://9to5mac.com/2026/10/22/arc-browser-gets-a-sunset-date-and-users-have-two-months-to-move-on/ | R (sunset 22 Dec 2026 re-checked) |
| https://www.theregister.com/2025/05/27/arc_browser_development_ends/ | R |
| https://techcrunch.com/2026/10/22/arc-browser-sunsets-december-22-as-the-browser-company-doubles-down-on-dia/ | S |

### Cyberduck
| URL | Status |
|---|---|
| https://docs.cyberduck.io/cyberduck/edit/ | R |
| https://docs.cyberduck.io/cyberduck/transfer/ | R |
| https://docs.cyberduck.io/cyberduck/bookmarks/ | R |
| https://github.com/iterate-ch/cyberduck/issues/5490, /10622, /10894, /12676, /13510, /13728, /14246, /15895, /16060, /17161, /17687, /18290, /18297, /18739 | R |

### ForkLift
| URL | Status |
|---|---|
| https://binarynights.com/ | R |
| https://pawelgrzybek.com/forklift-4-ready-or-not/ | R |
| https://blog.binarynights.com/2023/09/06/showing-appreciation-to-our-loyal-users-an-important-update/ | R |
| https://blog.binarynights.com/2023/11/17/forklift-4-0-5-is-available/ | S |
| https://blog.binarynights.com/2024/01/30/forklift-4-0-7-is-available/ | S |
| https://setapp.com/uk/apps/forklift/customer-reviews | S |

### Other products cited
| URL | Status |
|---|---|
| https://github.com/Eugeny/tabby/issues/9333, /7533, /11539 | S (titles) |
| https://github.com/folke/which-key.nvim | R |
| https://github.com/nikitabobko/AeroSpace | R (README) |

## Terminal accessibility
| URL | Status |
|---|---|
| https://github.com/microsoft/terminal/issues/634, /6232, /6319, /7000 | R |
| https://download.nvaccess.org/documentation/userGuide.html | R |
| https://github.com/nvaccess/nvda/issues/13157, /19503, /20253, /20902 | R |
| https://gitlab.com/gnachman/iterm2/-/work_items/11832, /11995, /12794, /12920 | R |
| https://github.com/xtermjs/xterm.js/issues/3247, /5382, /5881 | R |
| https://github.com/wezterm/wezterm/issues/913 | R |
| https://github.com/kovidgoyal/kitty/issues/10874 | R |
| https://github.com/alacritty/alacritty/issues/5933 | R |
| GNOME Terminal / VTE + Orca (GNOME GitLab) | F (HTTP 406), not verified |

## General UX research and desktop-app complaints
| URL | Status |
|---|---|
| https://www.nngroup.com/articles/complex-application-design/ | R |
| https://www.nngroup.com/articles/ui-accelerators/ | R |
| https://www.nngroup.com/articles/response-times-3-important-limits/ | R |
| https://www.nngroup.com/articles/skeleton-screens/ | R |
| https://www.nngroup.com/articles/progress-indicators/ | R |
| https://www.nngroup.com/articles/animation-duration/ | R |
| https://www.nngroup.com/articles/dark-mode/ | R |
| https://www.nngroup.com/articles/onboarding-tutorials/ | R |
| https://www.edwardtufte.com/notebook/sparkline-theory-and-practice-edward-tufte/ | R |
| Bloomberg Terminal UX pages | F (403) |
| https://danluu.com/term-latency/ | R |
| https://danluu.com/input-lag/ | R |
| https://pavelfatin.com/typing-with-pleasure/ | R |
| https://ics.uci.edu/~gmark/chi08-mark.pdf | R |
| https://ics.uci.edu/~gmark/CHI2005.pdf | R |
| https://sre.google/sre-book/monitoring-distributed-systems/ | R |
| https://www.pagerduty.com/resources/digital-operations/learn/alert-fatigue/ | R |
| https://josephg.com/blog/electron-is-flash-for-the-desktop/ | R |
| https://news.ycombinator.com/item?id=27641010 | R (via hn.algolia.com API) |
| https://www.windowslatest.com/2025/12/06/discord-admits-its-windows-11-app-is-a-resource-hog-tests-auto-restart-when-ram-usage-exceeds-4gb | R |
| https://slack.engineering/rebuilding-slack-on-the-desktop/ | S |
| https://www.microsoft.com/en-us/microsoft-365/blog/2023/03/27/welcome-to-the-new-era-of-microsoft-teams/ | S |
| https://www.bleepingcomputer.com/news/microsoft/microsoft-releases-faster-new-teams-app-for-windows-and-mac-pcs/ | S |
| https://dev.to/gethopp/tauri-vs-electron-performance-bundle-size-and-the-real-trade-offs-1el4 | S |
| https://github.com/tauri-apps/tauri/issues/5889 | S |
| https://mail.openjdk.org/pipermail/openjfx-dev/2023-September/042758.html | S |
| https://1password.community/discussion/comment/478538 | S |
| https://bugzilla.mozilla.org/show_bug.cgi?id=1353294 | S |
| https://lists.opensuse.org/archives/list/bugs@lists.opensuse.org/message/UXNZBYLB2VENNAWYGPKVV34MXPZJFO7K | S |
| https://discussions.apple.com/thread/255703422, /254008885, /256054548 | S |
| https://pureinfotech.com/enable-disable-remember-window-locations-windows-11/ | S |
| https://github.com/storytold/craft-launcher/issues/1215 | S (title) |
| https://github.com/aniketchakraborty12/Keepsake/issues/65 | S (title) |
| https://www.cochrane.org/CD013244/EYES_do-blue-light-filtering-spectacle-lenses-reduce-digital-eye-strain | S |
| https://informahealthcare.com/doi/abs/10.1080/00140139.2013.790485 | S (abstract; summarised via NN/g) |

## Production-incident postmortems
| URL | Status |
|---|---|
| https://about.gitlab.com/blog/2017/02/10/postmortem-of-database-outage-of-january-31/ | R |
| https://aws.amazon.com/message/41926/ | R |
| https://www.datacenterknowledge.com/outages/admin-error-brings-down-joyent-s-ashburn-data-center | R |
| https://www.pcworld.com/article/439491/outage-caused-by-single-admin-mortifies-cloud-provider-joyent.html | S |
| https://aws.amazon.com/about-aws/whats-new/2025/08/aws-management-console-assigning-color-aws-account | S |

## Known gaps (not researched or not reachable this session)
- Reddit threads (r/sysadmin, r/networking, r/commandline): not fetched.
- G2 and Capterra review text.
- How Figma and Slack handle native vs custom chrome.
- GNOME Terminal/VTE accessibility.
- Astigmatism halation and pure-black vs near-black evidence.
- Notification-badge research.

M01's database may close some of these gaps.
