# MyTerm competitor and reference-product UX analysis

Card T3.0 · version 1.0 · 2026-11-27 · status: research input
Related: [DESIGN_RESEARCH.md](DESIGN_RESEARCH.md) (§9 Raise in design review) · [USER_PAIN_POINTS.md](USER_PAIN_POINTS.md) · [DESIGN_PRINCIPLES.md](DESIGN_PRINCIPLES.md) · [REFERENCE_SOURCES.md](REFERENCE_SOURCES.md)

**Rules followed.** This file records patterns only. No branding, assets or complete layouts are copied. Everything is paraphrased, with at most one short quote per source. All links were accessed 2026-11-27.

**Evidence quality.** GitHub issues and discussions, official docs and changelogs are primary. Reddit, G2 and Capterra could not be fetched in this session (blocked, or the search budget ran out). Claims seen only in search summaries are marked *(summary)*. M01's bug database ([../research/USER_PAIN_POINTS.md](../research/USER_PAIN_POINTS.md)) carries the defect-level evidence.

**Verdict scale (fit for 8-hour work on production devices):** ✅ adopt · ◐ adopt with changes · ✗ avoid.

## Summary matrix
| Product | Strongest pattern for us | Strongest warning | Fit |
|---|---|---|---|
| Linear | One command menu plus two-key "go" sequences; quiet chrome | Opinionated rigidity | ✅ |
| Raycast | Enter = primary action; ⌘K = actions on the selected item; strict alias tier | Core tool turned into an AI upsell | ✅ |
| Ghostty | Native chrome, GPU grid; palette exposes every action; OSC 133 marks without blocks | No copy mode; a11y incomplete; Linux regressions | ✅ |
| Warp | Per-command actions; per-host "never install" list; network log | Input editor, forced blocks, AI surfaces, login wall | ◐ (actions only) |
| Termius | Group inheritance; identities; status dots for "needs input" | Account and cloud dependency, data loss, unguarded broadcast | ◐ |
| MobaXterm | Breadth in one tree; MultiExec scroll sync | SFTP pane follows a guessed host; modal multi-exec; Windows-only | ◐ (breadth, not heuristics) |
| VS Code | Explicit key routing between app and shell; command decorations; Accessible View | Chords grab Ctrl+K; focus theft; remote server agent | ✅ (routing, a11y) |
| JetBrains | Search Everywhere with synonyms and assign-shortcut-in-place; graded viewing modes | New UI forced on heavy users; AI widgets survive "off" | ✅ / warning |
| Obsidian | Files as truth; named workspaces; deferred tab loading | Startup cost of restored state at scale; Electron memory | ✅ |
| Arc | Vertical tab sidebar; peek overlay | Vendor sunset; account lock-in; novelty tax | ◐ (trust lesson) |
| Cyberduck | Transfer queue conflict rules; upload-on-save with versions | Floating transfer window hides prompts; edit truncation; donation nag | ◐ |
| ForkLift | Dual pane + reorderable queue + saved sync | v4 rewrite slowed 30k-item scans with no progress | ✅ (with progress rules) |

---

## 1. Linear (issue tracker; reference for keyboard-first speed)
**Patterns worth adopting**
- **One command menu, plus two-key navigation sequences.** Cmd/Ctrl+K reaches any action by name. "G then I"-style sequences jump between areas, and `?` lists every shortcut ([navigating Linear](https://linear.app/enablement/guide/navigating-linear)). This maps to UI_SPEC §3.2 (the box) and the §6 Leader. The sequences are evidence that a prefix layer is learnable by non-vim users.
- **Contextual command menu.** The same searchable menu opens next to the invoking element, as a context menu ([changelog 2019-10-07](https://linear.app/changelog/2019-10-07-contextual-command-menu)). One component serves both the box and context menus, so filtering is consistent.
- **Themes generated from base, accent and contrast in a perceptual colour space.** This replaced many hand-set variables, and a contrast input yields high-contrast variants ([redesign post](https://linear.app/now/how-we-redesigned-the-linear-ui)). Relevant to T3.2's single token source and HC themes, though our palette is fixed and checked, not user-generated.
- **Quieter chrome so content dominates.** The 2026 refresh dimmed navigation and unified headers ([changelog 2026-03-12](https://linear.app/changelog/2026-03-12-ui-refresh)). Consistent with §17.5 "terminal is the deepest plane".

**Complaints**
- Rigid, opinionated workflows; limited customisation (G2 and Product Hunt reviews, *summary*).
- Slowness in large workspaces, acknowledged by Linear in 2021 (*summary*).
- Weak mobile app.

**Verdict ✅.** Speed, density and the menu-plus-sequences model transfer directly. Our "everything rebindable, text keymap" (§6) is the guard against Linear's rigidity.

## 2. Raycast (launcher; reference for the box)
**Patterns worth adopting**
- **Enter runs the primary action; ⌘K opens an action panel for the selected item.** Each action shows its shortcut, so the panel teaches itself ([manual: action panel](https://manual.raycast.com/action-panel)). Proposed for the box in DESIGN_RESEARCH RF-8.
- **Aliases use strict prefix matching above fuzzy results.** Hotkey conflicts are flagged, and reassigning a hotkey removes it from the old owner ([aliases & hotkeys](https://manual.raycast.com/command-aliases-and-hotkeys)). Session aliases ("fw1") would meet the §11 "≤ 6 chars to rank first" target deterministically. Conflict marking belongs in the ShortcutEditor (T3.2).
- **Favourites section above ranked results; learned ranking resettable per item** (search-bar docs, *summary*). Fits the fixed result groups: Favourites can be the first sub-group inside Sessions without breaking group order.
- **Fallback commands when nothing matches.** The query goes to user-ordered fallbacks ([fallback commands](https://manual.raycast.com/fallback-commands), *summary*). Our equivalent is "Connect to `typed host`" as the fixed last group (DES-003 C1). Keep it last, and never the default on Enter when a saved session matched.

**Complaints**
- **AI credit pricing change (Sept 2026).** Users felt the core tool was being repurposed for a paid AI tier ([ifun.de](https://www.ifun.de/raycast-veraergert-nutzer-mit-neuem-ki-preismodell-288857/)).
- **Windows version lacks parity.** The hotkey sometimes fails to register after login (*summary*: Notebookcheck, Windows Report).
- **Extension API requests** for root search and the root action panel: [extensions#33706](https://github.com/raycast/extensions/issues/33706), [#26753](https://github.com/raycast/extensions/issues/26753).

**Verdict ✅.** The single entry point with a per-row action panel suits all-day keyboard work. The pricing backlash supports UI_SPEC's free, no-account, AI-off-means-absent stance.

## 3. Ghostty (terminal; reference for native chrome and restraint)
**Patterns worth adopting**
- **Native platform widgets for tabs, splits and menus; GPU rendering only for the grid** ([features](https://ghostty.org/docs/features)). This aligns with the R1 §2.1 native menus. It is also why macOS assistive tech can at least see Ghostty's window structure.
- **A command palette that runs every action, bound or not**, and since 1.3 also finds running terminals by title or directory ([1.2.0 notes](https://ghostty.org/docs/install/release-notes/1-2-0), [1.3.0 notes](https://ghostty.org/docs/install/release-notes/1-3-0)). Independent confirmation of the merged box (§3.2).
- **OSC 133 prompt marks drive command-finished notifications** (never / unfocused / always, with a threshold), copy-output, jump-to-prompt and click-to-move in the prompt, all **without an input editor** ([1.3.0 notes](https://ghostty.org/docs/install/release-notes/1-3-0)). This is the best evidence that §16 "classic stream + marks, no input editor" can deliver most of what users like about blocks.
- **Key tables.** Modal binding sets with an on-screen indicator, like tmux prefixes ([1.3.0 notes](https://ghostty.org/docs/install/release-notes/1-3-0)). This matches the Leader with its status-bar `LEADER` indicator.
- **Memory relief for many tabs**: compressed idle scrollback, GPU resources freed for hidden tabs (1.4, *summary*). Relevant to 100-tab budgets.

**Complaints**
- **No Windows build:** [discussion #2563](https://github.com/ghostty-org/ghostty/discussions/2563), the top request.
- **No keyboard copy mode:** [#3488](https://github.com/ghostty-org/ghostty/discussions/3488).
- **GTK scrollback search arrived late:** [#189](https://github.com/ghostty-org/ghostty/issues/189), closed 2025-11-30.
- **No scrollback restore after restart:** [#1847](https://github.com/ghostty-org/ghostty/issues/1847).
- **Linux GTK regressions this month:**
  - typing lag on Intel/Wayland, [#15370](https://github.com/ghostty-org/ghostty/discussions/15370) and [#15367](https://github.com/ghostty-org/ghostty/discussions/15367);
  - CPU spin after a Mesa upgrade, [#15281](https://github.com/ghostty-org/ghostty/discussions/15281);
  - blurry text in splits, [#15314](https://github.com/ghostty-org/ghostty/discussions/15314).
- **Low demand for a settings GUI:** [#2354](https://github.com/ghostty-org/ghostty/discussions/2354) has about 14 upvotes, and HN commenters praise the text config ([HN 1.4 thread](https://news.ycombinator.com/item?id=50261998)).

**Verdict ✅.** Ghostty's quiet, native, marks-not-blocks philosophy is the closest match to UI_SPEC. Its gaps are a keyboard selection/copy mode (R1 Leader `y` covers this), accessibility, and Linux rendering regressions. Those gaps are exactly where MyTerm should be measurably better.

## 4. Warp (terminal, now an "agentic development environment"; client AGPL-3.0, about 66k stars)
**Patterns worth adopting**
- **Per-command actions:** copy command, copy output, jump to output start, re-input, bookmark ([blocks docs](https://docs.warp.dev/terminal/blocks)). Put these on command marks (hover and Leader) without block chrome, per §16.
- **"Never install on this host" list for remote helpers.** The SSH extension asks before installing anything and keeps a host denylist ([SSH docs](https://docs.warp.dev/terminal/warpify/ssh)). If MyTerm ever deploys anything remotely (shell-integration snippets, terminfo), it must ask per host, default to no for PROD, and remember "never".
- **Privacy controls with an in-app network log** ([privacy](https://docs.warp.dev/support-and-community/privacy-and-security/privacy)). A verifiable "telemetry off" fits the "Where is my data?" page (UI_MANDATE_REVIEW §27).
- **Vertical tabs** were added after demand ([#2155](https://github.com/warpdotdev/warp/issues/2155)). This supports the Open view (§3.3).

**Complaints**
- **Login wall.** [#900](https://github.com/warpdotdev/warp/issues/900) has about 460–500 reactions; the requirement was lifted in Nov 2024 ([blog](https://www.warp.dev/blog/lifting-login-requirement)).
- **The input editor replaces shell completion.** [#1811](https://github.com/warpdotdev/warp/issues/1811), about 370 upvotes, is still open.
- **Blocks can't be fully disabled:**
  - [#3189](https://github.com/warpdotdev/warp/issues/3189), closed as not planned;
  - [#3109](https://github.com/warpdotdev/warp/issues/3109), block highlighting;
  - [#5195](https://github.com/warpdotdev/warp/issues/5195), selection on click.
- **AI push:**
  - [#2808](https://github.com/warpdotdev/warp/issues/2808), disable AI;
  - [#5552](https://github.com/warpdotdev/warp/issues/5552), forced agent mode while typing;
  - [#8629](https://github.com/warpdotdev/warp/issues/8629), Feb 2026: 5–10 s to a usable prompt, CPU spikes, AI buttons visible with AI off.
- **SSH limits:** the remote helper requires glibc ≥ 2.31 and bash/zsh, and not from Windows ([SSH docs](https://docs.warp.dev/terminal/warpify/ssh)); channel errors [#1957](https://github.com/warpdotdev/warp/issues/1957), [#3398](https://github.com/warpdotdev/warp/issues/3398); clipboard broken over SSH [#10516](https://github.com/warpdotdev/warp/issues/10516).
- **Memory:** [#2611](https://github.com/warpdotdev/warp/issues/2611).
- **Accessibility:** "totally inaccessible" on Windows, [#3847](https://github.com/warpdotdev/warp/issues/3847).

**Verdict ◐.** Adopt the per-command actions and the privacy transparency. Avoid the input editor, default blocks, remote helpers, AI surfaces and accounts. Warp's own tracker supports UI_SPEC §16 and the "no AI affordances when off" rule point by point. It has real appeal: the star count and the demand for in-prompt selection ([Ghostty #6916](https://github.com/ghostty-org/ghostty/discussions/6916)). That is why blocks stay an *optional* view rather than being dropped.

## 5. Termius (cross-platform SSH client with cloud vault)
**Patterns worth adopting**
- **Group inheritance with per-field override.** Groups pass on credentials, jump hosts, proxy, startup snippets, environment variables and theme ([groups & tags](https://docs.termius.com/organize-and-connect-to-hosts/groups-and-tags.md)). Same model as `_folder.toml` defaults (§7) and the session-form inheritance spike (T-1).
- **Reusable identities** (keys and users) referenced by many hosts; FIDO2 support.
- **Saved workspace templates** restoring layout, directories and commands; a Focus view and split up to 16 panes ([workspaces](https://docs.termius.com/terminal/workspaces.md)).
- **Status dots on sessions:** one colour means "needs input", another means "error". A quiet, non-modal pointer to an auth prompt in another tab. Our equivalent is the tab glyph state for a pending auth card (glyph shape, not colour alone).

**Complaints**
- **Trustpilot score 2.4 from 17 reviews** ([Trustpilot](https://ca.trustpilot.com/review/termius.com)). Main themes:
  - hosts, keys and snippets lost after logout, update or password reset;
  - no export;
  - slow SFTP that freezes on deleting more than 1,000 files;
  - sync and serial paywalled;
  - **an update popup that interrupted keyboard input during a connection**.
- **An account has been part of the product from the start** ([FAQ](https://docs.termius.com/help-center/faq/why-am-i-required-to-create-an-account)).
- **Broadcast has no documented confirmation or per-pane opt-out** (workspaces docs).

**Verdict ◐.** The data model suits the work. The cloud and account dependency, lack of export and unguarded broadcast are what UI_SPEC §3.9 (Run-on-N first), §7 (local files, export) and "no account" exist to prevent.

## 6. MobaXterm (Windows all-in-one; the incumbent our users migrate from)
**Patterns worth adopting**
- **Breadth in one saved-session tree:** SSH, Telnet, RDP, VNC, SFTP, serial, plus an embedded X server ([features](https://mobaxterm.mobatek.net/features.html)). This breadth is why users stay (UI_SPEC §1).
- **MultiExec details:** synced scrolling across panes, a toggle for all terminals, paste confirmation ([changelog](https://mobaxterm.mobatek.net/download-home-edition.html)). Adopt scroll-sync as an option in Run-on-N result comparison (P1).
- **Macros recorded from typed input** → snippets (P1).
- **Master password with brute-force delay and Windows Hello; an admin policy can forbid "remember master password"** (changelog). Precedent for policy locks (§5).
- **Session tree marks open sessions with dots** (26.1). We already show open state in the tree and box.

**Complaints**
- **Free-tier caps:** 12 sessions, 2 tunnels, 4 macros ([editions](https://mobaxterm.mobatek.net/download.html)); price and UI friendliness criticised on [AlternativeTo](https://alternativeto.net/software/mobaxterm/about/).
- **SFTP browser loses the terminal's host or path.** The "follow terminal folder" feature is experimental and breaks after tab switches, noisy shell start-up or multiple hops ([SuperUser question title](https://superuser.com/questions/1804247/mobaxterm-file-browser-not-following-terminal-after-multiple-ssh-hops); page blocked). This is the failure UI_SPEC §3.5 (Files bound to connection identity) is designed around.
- **MultiExec paste-confirmation dialog froze**, fixed in 26.3 (changelog). Modal dialogs in multi-host flows are fragile.
- **Windows only.**
- **Cluttered or dated UI:** not verified this session (Reddit unreachable). See the M01 database.

**Verdict ◐.** Take the breadth, scroll sync and policy precedent. Leave heuristics that guess which host a panel belongs to, and modal multi-host dialogs.

## 7. VS Code (integrated terminal, Remote-SSH)
**Patterns worth adopting**
- **Explicit, documented key routing** between app and shell: commands that skip the shell, a send-to-shell override, chords allowed or not, Alt mnemonics off by default so Alt reaches the shell ([terminal advanced](https://code.visualstudio.com/docs/terminal/advanced)). Our keymap file should expose the same idea in plain terms: per-binding `when` context plus "reaches terminal: yes/no", shown in the Keyboard settings page (R1 §4.1.4).
- **Command decorations from shell integration:**
  - success/failure markers, also shown on the overview ruler;
  - copy output and rerun from a marker;
  - jump between commands;
  - sticky scroll of the current command;
  - recent commands and recent directories;
  - an audio cue on failure ([shell integration](https://code.visualstudio.com/docs/terminal/shell-integration)).

  Most of these map to R1 §2.16 command marks. The **failure audio cue and overview-ruler marks** are worth adding for screen-reader and long-scrollback use.
- **Accessible View** shows the terminal buffer as a plain document, with jump-by-command, auto-detected screen-reader mode, Accessibility Help, and a minimum-contrast setting ([accessibility](https://code.visualstudio.com/docs/configure/accessibility/accessibility)). The best direct reference for the §12 gate task "read the last command's output".
- **Native and custom title bar both offered** ([custom layout](https://code.visualstudio.com/docs/configure/custom-layout)). The native path's Linux bugs ([#188757](https://github.com/microsoft/vscode/issues/188757), [#130974](https://github.com/microsoft/vscode/issues/130974), [#197497](https://github.com/microsoft/vscode/issues/197497)) show both paths need equal testing.

**Complaints**
- **Ctrl+K taken from the terminal**, breaking nano and readline: [#93005](https://github.com/microsoft/vscode/issues/93005).
- **Terminal stole focus on process completion,** sending Ctrl+C to the wrong process: [#278571](https://github.com/microsoft/vscode/issues/278571). Direct evidence for §6's focus invariant.
- **Remote-SSH server agent:**
  - leaked memory per window, [remote-release#9778](https://github.com/microsoft/vscode-remote-release/issues/9778);
  - leaks after connection loss, [#11377](https://github.com/microsoft/vscode-remote-release/issues/11377);
  - fails on old glibc, [#9961](https://github.com/microsoft/vscode-remote-release/issues/9961).
- **Accessible View jumped to the bottom on new output**; "preserve cursor position" was added in 2026 ([#327358](https://github.com/microsoft/vscode/issues/327358)).
- **Palette too narrow for long paths:** [#85374](https://github.com/microsoft/vscode/issues/85374), about 400 reactions. Our box is 640 px wide (R1 §2.7), and hostnames, hop chains and paths will truncate. Truncate the middle, not the end, and allow resizing.
- **Requests to disable all AI and remove Copilot as the palette fallback:** [#246041](https://github.com/microsoft/vscode/issues/246041), [#195023](https://github.com/microsoft/vscode/issues/195023).
- **Idle CPU from cursor blink**, 13 % on a laptop: [#22900](https://github.com/microsoft/vscode/issues/22900).

**Verdict ✅** for key routing, marks and accessibility. **✗** for chords on Ctrl+letter and for any remote agent on production devices.

## 8. JetBrains IDEs (Search Everywhere, New UI)
**Patterns worth adopting**
- **Search Everywhere:**
  - tabbed scopes;
  - a `/` prefix for settings groups;
  - **user-defined synonyms**;
  - **assign a shortcut from a result in place**;
  - send results to a persistent window ([help](https://www.jetbrains.com/help/idea/searching-everywhere.html)).

  The box already has prefixes (DES-003 C1). Add synonyms (shared with settings search, UI_MANDATE_REVIEW §20), assign-shortcut-from-row, and "send results to Open view / Search dock".
- **Graded viewing modes,** with every hidden element still reachable by shortcut ([viewing modes](https://www.jetbrains.com/help/idea/ide-viewing-modes.html)). Same shape as Full/Compact/Focus (§2).
- **Main-menu placement choice** (merged, separate row, hamburger) and a compact mode ([New UI](https://www.jetbrains.com/help/idea/new-ui.html)). Evidence for RF-4: offer a real menubar option.
- **Honest degraded state while indexing:** the docs say what still works ([indexing](https://www.jetbrains.com/help/idea/indexing.html)). Same principle as stale/offline states (R1 §2.46, R2 §2h).
- **Per-project AI kill switch** (a `.noai` marker), but the chat window and widget remain until hidden manually ([disable AI](https://www.jetbrains.com/help/ai-assistant/disable-ai-assistant.html)). This is the residue anti-pattern UI_SPEC §8 P2 forbids.

**Complaints**
- **The New UI became the default in 2024.2.** Classic was moved to a plugin and its support end-dated ([Techzine](https://www.techzine.eu/news/devops/126504/jetbrains-users-struggle-with-transition-to-new-ui/)).
- **The plugin saw large download counts and broke with remote development** (*summary*, support-forum threads returned 403).

**Verdict ✅** for search and modes. The New UI backlash is the clearest warning in this study against forcing a pared-down layout on heavy users (RF-10).

## 9. Obsidian (local-first notes)
**Patterns worth adopting**
- **Plain files are the source of truth;** settings and hotkeys are per-vault files; the layout file can be excluded from Git; caches can be rebuilt ([data storage](https://obsidian.md/help/data-storage)). Precedent for linked TOML folders (§7) and the text keymap.
- **Named workspaces** saving tabs and sidebars, loaded from the palette ([workspaces](https://obsidian.md/help/plugins/workspaces)). Matches §14 presets plus user templates.
- **Recent commands at the top of the palette until typing starts;** then fuzzy matching, with shorter matches winning ([command palette](https://obsidian.md/help/plugins/command-palette)). Good empty-query behaviour for the box: recent tabs and sessions in their fixed groups.
- **Deferred loading of restored tabs** ([forum 118220](https://forum.obsidian.md/t/slow-app-load-time-on-android-clearing-workspace-mobile-json-fixes-it-obsidian-is-trying-to-load-multiple-tabs-which-arent-open/118220)). Same idea as cold tabs (§10).

**Complaints**
- **Mobile start-up of several minutes on 10k–86k-note vaults** (forum threads, *summary*).
- **Electron memory creep** (*summary*).
- **Sync cost** ([pricing](https://obsidian.md/pricing)).

**Verdict ✅.** Files-as-truth and deferred restore suit long sessions. Lesson: set a ceiling on restore cost as state accumulates (workspace with 100 cold tabs).

## 10. Arc (browser; maintenance mode in 2025, sunset 22 Dec 2026)
**Patterns worth adopting**
- **Vertical tab sidebar, toggled by one chord;** Spaces per context; a **peek** overlay for a link that can be dismissed or promoted to a tab ([arc.net](https://arc.net/)). Peek maps to previewing a session or file without leaving the current pane. Use it only as an overlay that never resizes the terminal (§2).

**Complaints and lessons**
- **The product is ending.** Arc goes away on 22 Dec 2026, and data migration is only to the vendor's successor ([9to5mac](https://9to5mac.com/2026/10/22/arc-browser-gets-a-sunset-date-and-users-have-two-months-to-move-on/), [The Register 2025](https://www.theregister.com/2025/05/27/arc_browser_development_ends/)).
- **The vendor's own post-mortem:**
  - a "novelty tax" of too much to learn;
  - low use of power features: about 5.5 % of daily users use more than one Space, 4 % use Live Folders.
  - The CEO wrote: "We built too much, too quickly." (Josh Miller, [letter to Arc members](https://browsercompany.substack.com/p/letter-to-arc-members-2025)).

**Verdict ◐.** The sidebar and peek suit long sessions. The trust lessons are more important:
- local data in open formats;
- no account;
- export always available;
- meta-features (presets, Leader, multiple workspaces) optional, with ordinary paths beside them. Arc's adoption numbers suggest most users never touch them.

## 11. Cyberduck (file transfer client)
**Patterns worth adopting**
- **Transfer queue that survives restart:**
  - per-transfer bandwidth caps and a concurrency cap;
  - **existing-file rules** (Prompt / Overwrite / Compare / Resume / Rename / Rename existing / Skip);
  - choice of reusing the browser connection or opening a new one ([transfers](https://docs.cyberduck.io/cyberduck/transfer/)).

  Adopt the rule set for R1 §2.20. Our auth broker (§3.6) makes "new connection" cost no extra prompt.
- **External edit with upload on save,** skipping uploads of unchanged files, and keeping a few prior versions remotely in a hidden folder ([edit](https://docs.cyberduck.io/cyberduck/edit/)). The docs mention no remote-change detection. Our §8 safe-save condition (compare mtime/size/hash, Overwrite / Keep mine / Open both) goes further. Keeping versions *on the remote* would write to production servers, so make it a local journal instead.
- **Portable bookmark files and import from other clients** ([bookmarks](https://docs.cyberduck.io/cyberduck/bookmarks/)). Precedent for the import wizard (R1 §2.39).

**Complaints**
- **Separate transfer window:** it pops up in the way ([#18297](https://github.com/iterate-ch/cyberduck/issues/18297)). With more than 20 queued items a clean-up prompt attaches to the hidden window and **the download silently never starts** ([#18739](https://github.com/iterate-ch/cyberduck/issues/18739)). Related: compact view, search, reorder and large-queue failures ([#5490](https://github.com/iterate-ch/cyberduck/issues/5490), [#14246](https://github.com/iterate-ch/cyberduck/issues/14246), [#10894](https://github.com/iterate-ch/cyberduck/issues/10894), [#12676](https://github.com/iterate-ch/cyberduck/issues/12676)).
- **Edit integrity:**
  - double Edit truncates large files ([#16060](https://github.com/iterate-ch/cyberduck/issues/16060));
  - the connection drops during edit and the save hangs ([#15895](https://github.com/iterate-ch/cyberduck/issues/15895));
  - a stream error on save ([#13728](https://github.com/iterate-ch/cyberduck/issues/13728)).
- **Donation prompt** after a crash and for paid users ([#17161](https://github.com/iterate-ch/cyberduck/issues/17161), [#18290](https://github.com/iterate-ch/cyberduck/issues/18290), [#17687](https://github.com/iterate-ch/cyberduck/issues/17687)).
- **Dark mode was a long-standing gap.**

**Verdict ◐.** The queue rules and upload-on-save loop are good. The floating window, prompts attached to hidden windows, and nags are anti-patterns. Evidence for docked transfers that never auto-open but show a badge (§2), and for "a prompt is always where the user looks".

## 12. ForkLift (macOS dual-pane file manager)
**Patterns worth adopting**
- **Dual pane with tabs per pane;** one- or two-way sync saved as a favourite; external diff; **reorderable transfer queue** with conflict rules, bandwidth limit, live activity and log; favourites inside remote servers; full keyboard operation; quick open across favourites and commands ([binarynights.com](https://binarynights.com/)). Fits the Files dual-pane mode (UI_MANDATE_REVIEW §14) and the transfer queue.

**Complaints**
- **The v4 rewrite was slower.** Sync analysis of about 30k files went from under 1 s to about 40 s, with no progress signal, and a parameter change restarted the scan. Fixed later ([pawelgrzybek.com](https://pawelgrzybek.com/forklift-4-ready-or-not/)).
- **v4 launched with no upgrade path,** and time-limited updates felt like a subscription ([binarynights blog](https://blog.binarynights.com/2023/09/06/showing-appreciation-to-our-loyal-users-an-important-update/)).
- **macOS only.**

**Verdict ✅,** with the rule that long scans show absolute progress, are cancellable, and keep their results when parameters change. A rewrite must keep feature parity: the perf regression suite (§10, R9) exists for this.

## 13. Terminal accessibility with screen readers (cross-product)
| Product / combo | State (2026-11) | Evidence |
|---|---|---|
| Windows Terminal + NVDA | Most mature. UIA text provider, prompt navigation, search result counts announced. NVDA can speak new text by diffing or UIA notifications. | [WT#634](https://github.com/microsoft/terminal/issues/634), [#6232](https://github.com/microsoft/terminal/issues/6232), [#6319](https://github.com/microsoft/terminal/issues/6319); [NVDA user guide](https://download.nvaccess.org/documentation/userGuide.html) |
| VS Code terminal | Accessible View, command navigation, audio cues, auto screen-reader mode | [VS Code accessibility](https://code.visualstudio.com/docs/configure/accessibility/accessibility) |
| iTerm2 / Terminal.app + VoiceOver | Output not read, or read off by one line; the review cursor jumps on new output | [iTerm2 #12794](https://gitlab.com/gnachman/iterm2/-/work_items/12794), [#11995](https://gitlab.com/gnachman/iterm2/-/work_items/11995), [#12920](https://gitlab.com/gnachman/iterm2/-/work_items/12920) |
| xterm.js (webview terminals) | Screen-reader mode reads output poorly with VoiceOver; duplicated speech from an extra live region; rows marked `aria-hidden` in the DOM renderer | [#3247](https://github.com/xtermjs/xterm.js/issues/3247), [#5382](https://github.com/xtermjs/xterm.js/issues/5382), [#5881](https://github.com/xtermjs/xterm.js/issues/5881) |
| Ghostty | macOS only, read-only, incomplete (wrong visible range, slow queries); milestoned for 1.5 | [#9932](https://github.com/ghostty-org/ghostty/issues/9932), [discussion #2351](https://github.com/ghostty-org/ghostty/discussions/2351) |
| Alacritty / WezTerm / kitty | No platform a11y; tracking issues open; maintainers decline or lack expertise | [alacritty#5933](https://github.com/alacritty/alacritty/issues/5933), [wezterm#913](https://github.com/wezterm/wezterm/issues/913), [kitty#10874](https://github.com/kovidgoyal/kitty/issues/10874) |
| Warp | Inaccessible on Windows; Linux and macOS trees open | [#3847](https://github.com/warpdotdev/warp/issues/3847), [#8979](https://github.com/warpdotdev/warp/issues/8979), [#11160](https://github.com/warpdotdev/warp/issues/11160) |
| NVDA itself | Hangs on output floods (Ctrl+C hard to send); reads hidden pager lines; cursor desync in nano over SSH | [nvda#20902](https://github.com/nvaccess/nvda/issues/20902), [#13157](https://github.com/nvaccess/nvda/issues/13157), [#19503](https://github.com/nvaccess/nvda/issues/19503) |
| GNOME Terminal (VTE) + Orca | **Not verified this session** (GNOME GitLab blocked) | — |

**Patterns for MyTerm** (inputs to §12 and O-1):
1. Expose the grid through the platform API (UIA / NSAccessibility with a correct visible range / AT-SPI), active only while assistive tech is running.
2. Announce new output politely, coalesced and throttled, from the real text (no duplicate hidden copy). Never block input or Ctrl+C while speaking.
3. An accessible buffer view that **keeps the review position** when output arrives.
4. Jump to the previous or next command and the last output via marks.
5. "Silence until prompt" for noisy commands.
6. Tell the alternate screen apart from the main buffer.
7. Announce auth cards in-pane, once.
8. Accessibility settings reachable without vision, auto-enabled on detection.

On macOS, VoiceOver interrupts itself, so prefer one summarised announcement ("42 lines, last: …") over a line-by-line stream.
