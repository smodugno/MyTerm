# MyTerm design research: platform guidelines and cross-platform conventions

Card T3.0 · version 1.0 · 2026-11-27 · status: **research input, not a decision**
Related: [COMPETITOR_UX_ANALYSIS.md](COMPETITOR_UX_ANALYSIS.md) · [USER_PAIN_POINTS.md](USER_PAIN_POINTS.md) · [DESIGN_PRINCIPLES.md](DESIGN_PRINCIPLES.md) · [REFERENCE_SOURCES.md](REFERENCE_SOURCES.md) · [UI_SPEC.md](UI_SPEC.md) v1.1

## 0. Method and limits
- **Purpose.** Inform and stress-test UI_SPEC v1.1, the design agreed in design review. This file does not replace any decision in it.
- **Raising conflicts.** Where a guideline conflicts with the spec, the conflict is listed in **§9 "Raise in design review"**. UI_SPEC is not edited.
- **How sources were read.** All sources are the current published versions, accessed 2026-11-27 (URLs in REFERENCE_SOURCES.md). Apple's HIG pages render with JavaScript, so they were read through Apple's own JSON data endpoints for the same pages.
- **Gaps.**
  - Some Microsoft pages redirected or returned 404. Those are focus visuals and the Windows App SDK compact sizing page; the facts from them come from search summaries and are marked as such.
  - GNOME GitLab refused automated fetches.
- **Quoting.** Everything is paraphrased, with at most one short quote per source.

## 1. Apple Human Interface Guidelines (macOS 26 era)
| Topic | Finding | Consequence for MyTerm |
|---|---|---|
| Menu bar | Fixed order: App · File · Edit · Format · View · app menus · Window · Help. **View and Window menus are expected even for single-window apps.** Items stay visible (disabled when not applicable), not hidden. The App menu holds About, Settings… (⌘,), Services, Hide, Quit. | The R1 §2.1 menu tree must map onto this order. Tabs and panes belong in Window (Show Previous/Next Tab, Move Tab to New Window, Merge All Windows). Sidebar, docks and Focus level belong in View. |
| Toolbars | A toolbar is optional, but every toolbar item must also exist as a menu command, because people can hide toolbars. | This supports "no toolbar row". It also obliges every title-row control (workspace switcher, box, indicators) and every identity-strip action to have a menu equivalent. |
| Windows | Custom windows must implement active and inactive states themselves (dimmed controls when inactive). Critical actions should not sit at the bottom edge, which is often off-screen. | Title row and indicators need an inactive state. R1 §2.1 already keeps environment bands at full strength when inactive; keep that. |
| Keyboard | Command is the primary modifier and Shift secondary. Use Option sparingly. **Avoid Control**, which the system uses heavily. Standard and system shortcuts are not to be reassigned: ⌘, ⌘Q ⌘W ⌘H ⌘M ⌘` ⌘Space ⌘? ⌘T (officially the Fonts window). Ctrl+Space (input source) and Ctrl+arrows (Spaces) are system-owned. Menus list modifiers as ⌃⌥⇧⌘. | Consistent with UI_SPEC §6 ("never Ctrl+key on macOS"). The system-owned Ctrl+Space and Ctrl+arrows may never reach a remote shell: document this and offer a pass-through note. ⌘T for new tab is a universal terminal convention despite the Fonts reservation. |
| Sidebars | Leading side. Should not be hidden by default. View ▸ Show/Hide Sidebar. On macOS 26 the system sidebar floats in the glass layer. | Matches the pinned sidebar in Full chrome. Don't use a system floating sidebar if panes must stay opaque (§9 RF-6). |
| Focus | Do not move focus without a user action. | Directly supports UI_SPEC §6's "no background event moves focus". |
| Accessibility | macOS controls are 28×28 pt by default, minimum 20×20 pt. Text contrast 4.5:1 (3:1 for large text), with a higher-contrast variant under Increase Contrast. Under Reduce Motion, replace movement with fades. Text should be enlargeable to about 200 %. Don't rely on colour alone. | 24 px targets exceed Apple's minimum. The 7:1 body target exceeds Apple's. "Glyph plus text tag" carries meaning (UI_SPEC §9). |
| Typography | macOS body text is 13 pt, minimum 10 pt; there is no Dynamic Type on macOS. Use the system UI font, and monospace for code. | UI_SPEC §9 (12/13/14 body, 11 floor, platform UI font) complies. |
| Materials / Liquid Glass | Liquid Glass is a functional layer for controls and navigation floating above content. It is not for the content layer. System components adopt it automatically, and it responds to Reduce Transparency and Increase Contrast. | **The native menu bar, context menus and popovers will be translucent on macOS 26 regardless of our tokens.** See §9 RF-6. |
| Dark mode | Apps should avoid their own appearance setting and follow the system. Custom colours should aim for about 7:1 with small text. | UI_SPEC §9 ships dark, light and HC, with "system" as a T3.2 theme option. The default is not stated. See RF-1. |
| Notifications | Notifications are not shown while the app is frontmost; show the information in-app. Use alerts, not notifications, for errors. Badges are for counts only. | Fits R1 §2.44: in-pane for the focused pane, toasts for events elsewhere, OS notifications only when the app is in the background (and opt-in). |
| Mac + touch (added 2026-10-28) | Larger targets for touch input without reducing overall density. | Future "touch-enlarged" target mode; not P0. |

## 2. Microsoft Fluent 2 and Windows app design
| Topic | Finding | Consequence |
|---|---|---|
| Title bar | Standard height is 32 epx; **48 epx is recommended when the title bar holds a search box**. All non-interactive space must be draggable. Right-click opens the system menu and double-click toggles maximise. Title-bar content goes semi-transparent when the window is inactive. Tabs may live in the title bar with caption buttons on the right. The system owns the caption buttons. | Our title row (34–38 px, R1 §3.5) is shorter than Windows' recommendation for a search box. See RF-5. |
| Snap layouts | Shown on hover over the maximise button (and Win+Z). Custom title bars break snap layouts unless the maximise region reports `HTMAXBUTTON` or the system draws the caption buttons. Minimum window width should be ≤ 500 epx, ideally ≤ 330. | Hard requirement for the custom title row on Windows. Test it in M04. Our 1024×600 minimum layout is fine. A minimum window width should exist and stay small. |
| Materials | Mica, an opaque wallpaper tint, is *recommended* as the base for long-lived windows. Acrylic is for transient surfaces. Both fall back to solid colour (transparency off, battery saver, inactive window, contrast themes). | Opaque surfaces equal Microsoft's own fallback, so there is no conflict with "no translucency". |
| Typography | Segoe UI Variable. Ramp: Caption 12/16, Body 14/20, Subtitle 20/28. **Minimum 12 epx regular / 14 epx semibold.** Prefer Semibold to Bold. | **11 px Compact tags and status bar fall below Windows' floor** (RF-2). Body 12–14 is fine. |
| Density | 4 epx grid. Compact sizing targets 32 epx controls versus 40 for standard (from a search summary; the page redirects). | Our 24/28/32 rows are denser than Fluent compact. That is deliberate for terminal work, and WCAG 2.5.8 still holds at 24. |
| Keyboard | Bare Alt shows keytips (access keys). Win32 guidance asks for access keys on all menu items, no Alt+letter shortcuts and no Ctrl+Alt (AltGr). Ctrl+Shift+letter is the range for less frequent commands. **F6 / Shift+F6 cycle panes**; F1 help, F2 rename, F5 refresh. Show shortcuts in menus and tooltips. Customisation is expected when there are many shortcuts. | Ctrl+Shift as the app modifier is endorsed by Microsoft's own guidance and Windows Terminal precedent. Bare Alt doing nothing, and F-keys owned by the terminal, depart from Windows norms (RF-4). |
| Focus visuals | Two-tone focus visual (2 px outer and 1 px inner); retemplated controls must keep an equivalent (search summary; page 404). | Our focus token should be two-tone so it survives on accent fills and in HC themes. |
| Contrast themes | Typically ≥ 7:1. The user chooses and edits the palette. **Use system colour resources, never hard-coded colours, in contrast themes.** 2 px borders on flyouts. | Our HC theme must *map to* Windows contrast-theme colours when one is active, not ship our own HC palette over it. The glyph shape keeps meaning when hues are replaced (UI_SPEC §9 already guarantees this). |
| Text scaling | Text-only scaling from 100 % to 225 %, separate from display scale. Layouts must reflow and avoid fixed heights. | Fixed px row heights must grow with text scale (RF-3). The T3.3 matrix covers display scale only. |
| Motion | 167/250/333 ms for movement; minimum fade 83 ms. Fluent asks for a "no motion" option and motion limited to the focused element. | Our ≤ 120 ms cap is faster than Windows norms. Acceptable and arguably better for experts (RF-9). |
| Notifications | Avoid noise, use silent delivery to Notification Center for low-value items, respect Focus sessions, remove stale ones. | Respect OS Do Not Disturb / Focus; retract resolved notifications (RF-7). |
| DPI | Per-Monitor V2 awareness. Re-layout on `WM_DPICHANGED` using the suggested rectangle. | M04 requirement; VR at 125/150/175 %. |

## 3. GNOME HIG (libadwaita)
| Topic | Finding | Consequence |
|---|---|---|
| Header bars | Draggable bar with window controls and a small number of controls: actions at the start, title or view switcher in the centre, menus at the end. | Our title row is a header bar in GNOME terms; keep it sparse, as UI_SPEC §2 does. |
| Primary ("Main Menu") | Hamburger at the end of the header bar, labelled "Main Menu". It ends with Preferences, Keyboard Shortcuts, Help, About (About is required). **No Close or Quit in the primary menu.** Access keys on every item. 3–12 items; no nested submenus. | Our single `[=]` menu tree holding every command breaks GNOME's size and nesting rules (RF-4). |
| Keyboard | Ctrl+W close, Ctrl+Q quit, F1 help, **F9 toggle side pane, F10 open menu**, Ctrl+? shortcuts, Ctrl+, preferences. Avoid Alt (access keys); Super is reserved. Shift+F10 or Menu key opens context menus. **The HIG has no guidance for terminals.** GNOME Terminal's own Ctrl+Shift convention is the de-facto standard. | Same F-key tension as Windows (RF-4). Shift+F10 / Menu key for context menus must work outside the terminal. |
| Adaptive | Support 1024×600 at minimum. Restore window size. Cap content width on huge windows. | Matches the T3.3 matrix (1024×600). |
| Utility panes | Left if the pane affects the main view, right if subordinate. F9 toggles. Overlay when narrow. | Matches Sessions (left) and Files dock (right), and overlay sidebar in Compact. |
| Typography | Adwaita Sans. **Don't hard-code font sizes**; use the style classes or relative sizes. | Derive our px ramp from the system font size rather than fixing it (RF-3). |
| Feedback | Toasts bottom-centre, transient, for in-app events (undo). System notifications only when the user is elsewhere; remove stale ones. | Our toasts are bottom-right, so they don't cover the prompt of the focused pane. Deliberate deviation; keep it. |
| Decorations | **Mutter does not implement `xdg-decoration`**, so on GNOME Wayland every app draws its own decorations (client-side). | "Use native title bar" cannot mean server-side decorations on GNOME Wayland (RF-5). Read the button layout from the XDG portal `button-placement` setting. |
| Accessibility | Test with High Contrast, Large Text, keyboard only and Orca. Every element needs an accessible name. | Part of the §12 release gate. |

## 4. KDE HIG
| Topic | Finding | Consequence |
|---|---|---|
| Philosophy | "Simple by default, powerful when needed." Essential actions are never hidden behind hover, shortcuts or gestures. Show progress after about 1 s. Restore window size and position. Every action has an assignable shortcut. Apply settings immediately. | Strong match to the chrome dial plus the "everything rebindable" keymap. Tension: core actions reachable *only* through the box or Leader would violate "not hidden behind shortcuts". Every core action must also be in a menu, rail or strip. |
| Menus | A hamburger menu is fine for about 15 curated actions or fewer. **Beyond that, offer a real menubar** (Ctrl+M toggles it, F10 opens it). Keep Quit out of the hamburger. Disable irrelevant items rather than hiding them. | Our full command tree behind one button exceeds this (RF-4). |
| Standard shortcuts | Preferences Ctrl+Shift+, · Configure Shortcuts Ctrl+Alt+, · Full screen Ctrl+Shift+F · Show Menubar Ctrl+M · Paste Selection Ctrl+Shift+Insert. | KDE's full-screen chord Ctrl+Shift+F collides with our Find-in-scrollback on Linux. KDE users run apps with their own maps, so this is minor; note it in the KDE keymap preset. |
| Status changes | Change the affected element itself rather than posting a message. Inline messages when attention is needed. No system notifications while the window is in the foreground. | Same rule as R1 §2.44 (in-pane for the focused pane). |
| Accessibility | Everything keyboard-reachable. Focus distinguishable from selection in an inactive view. Test at system font size 14. With animations off, transitions are instant. **No blinking except the text cursor.** | Supports cursor blink off by default and 0 ms reduced motion. Test at OS font 14 (RF-3). |

## 5. WCAG 2.2 (W3C Recommendation, edition 2024-12-12) and WCAG2ICT
**How WCAG2ICT applies it to non-web software** (W3C Group Note, 2025-12-11):
- A "web page" is read as a "software program".
- CSS px are read as the platform unit: pt on macOS, epx on Windows.
- 4.1.3 Status Messages is met through the platform accessibility APIs: UIA, NSAccessibility and AT-SPI.
- 1.4.12 Text Spacing applies only where the UI is markup that lets users override spacing, which is relevant if the M02 stack is a webview.

| Criterion | Level | Application to MyTerm | UI_SPEC status |
|---|---|---|---|
| 2.4.11 Focus Not Obscured (Minimum) / 2.4.12 (Enhanced) | AA / AAA | The focused element must not be (fully / at all) hidden by our own overlays. | §18 "overlays and toasts never cover the focused element" meets AAA 2.4.12. |
| 2.4.13 Focus Appearance | AAA | Indicator at least as large as a 2 px perimeter, with ≥ 3:1 change. | Adopt as the token rule for `focus.ring` (T3.2). |
| 2.5.7 Dragging Movements | AA | Single-pointer, non-drag alternative for tab reorder, split, resize and drag-drop transfer. | §18 covered. |
| 2.5.8 Target Size (Minimum) | AA | 24×24 or spacing exception. | §9/§18: 24 px in every density. |
| 3.2.6 Consistent Help | A | Help entry (cheat sheet, docs, diagnostics) in a consistent place. | Keep Help in the menu and `?` in the Leader layer consistently. |
| 3.3.7 Redundant Entry | A | Don't re-ask host, user or jump chain within one flow (session dialog, paste-to-connect, import). | Consistent with §15; add as a review check. |
| 3.3.8 Accessible Authentication (Minimum) | AA | No cognitive test without an assist. **Paste and password managers count as the assist**, so never block paste in passphrase, OTP or fingerprint fields. | §18 already allows paste in fingerprint confirmation. Extend it explicitly to auth cards (no conflict). |
| 1.4.3 / 1.4.6 / 1.4.11 Contrast | AA / AAA / AA | 4.5:1 / 7:1 text; 3:1 for UI components and states. | §9 exceeds AA (body 7:1). |
| 2.1.4 Character Key Shortcuts | A | Single-key shortcuts (Leader follow-ups, cold-tab hint keys, file list type-ahead) must be scoped to focus or remappable. | Leader keys are scoped to the Leader state; fine. |
| 2.2.2 Pause, Stop, Hide | A | Blinking longer than 5 s must be stoppable: cursor blink, SGR blink text, pulsing indicators. | Cursor blink off by default (§10). Add "SGR blink renders steady under reduced motion". |
| 2.3.3 Animation from Interactions | AAA | Interaction-triggered motion can be disabled. | §3.10: 0 ms under reduced motion. |
| 4.1.3 Status Messages | AA | Announce toasts, transfer completion and reconnects without moving focus. | R1 §2.44: polite/assertive live regions, rate-limited. |

## 6. Cross-platform conventions that matter for MyTerm
| Concern | macOS | Windows | GNOME | KDE | MyTerm stance (UI_SPEC) and research note |
|---|---|---|---|---|---|
| Where menus live | Global menu bar (required View/Window/Help) | Menu bar or hamburger; bare Alt shows keytips | Primary "Main Menu" hamburger, ≤ 12 items, no Quit | Hamburger ≤ ~15 items, else menubar (Ctrl+M) | macOS native menu bar; Win/Linux `[=]` with the full tree. Research: offer an optional real menubar on Win/Linux (RF-4). |
| Settings item & chord | App ▸ Settings… ⌘, | No standard; Windows Terminal uses Ctrl+, | Preferences, Ctrl+, | Preferences, Ctrl+Shift+, | `Cmd+,` / `Ctrl+,` (Ctrl+, has no control-sequence meaning). Name it "Settings" on macOS/Windows and "Preferences" on GNOME/KDE. |
| Quit | Quit, ⌘Q (Option → "Quit and Keep Windows") | Exit, Alt+F4 | Ctrl+Q; not in primary menu | Ctrl+Q; not in hamburger | ⌘Q and Alt+F4 must route to the "restart/close N sessions" sheet (DES-002) when sessions are open. Ctrl+Q on Linux belongs to the terminal (XON), so use Ctrl+Shift+Q. |
| Help | ⌘? searches menus | F1 | F1, Ctrl+? | F1 | F1 belongs to the terminal (mc, htop). Help via menu, `?` in the Leader layer and the box. F1 works when focus is outside a terminal. |
| Window controls | Leading (left), system-drawn traffic lights | Trailing (right), system caption buttons, snap layouts | CSD required on Wayland; layout from the portal `button-placement` setting | KWin can draw SSD | Custom title row with platform-correct placement; native title bar option (RF-5). |
| App modifier | ⌘ | Ctrl+Shift (endorsed range) | Ctrl (apps); Ctrl+Shift (terminals, de-facto) | Ctrl; Ctrl+Shift common | UI_SPEC §6 confirmed by Win32 guidance, Windows Terminal and GNOME Terminal practice. |
| Pane cycling | — | F6 / Shift+F6 | F6 common | F6 common | Not in UI_SPEC. Add F6 cycling *when focus is outside a terminal*, with a Leader equivalent (RF-4). |
| Context menu key | Ctrl-click | Shift+F10, Menu key | Shift+F10, Menu key | Shift+F10, Menu key | Shift+F10 reaches the terminal by rule. The Menu key and the Leader layer must open context menus for focused pane items. |
| Display scaling | @1x/@2x only | Per-monitor, 100–500 %, fractional; Per-Monitor V2 required | `fractional-scale-v1` (Mutter, KWin, Sway, Hyprland; not Weston) | Fractional via KWin | VR matrix at 100–200 % (T3.3). Snap 1 px separators and radii to device pixels at 125/150 %. |
| Text scaling | None system-wide (app zoom) | 100–225 % text-only | Large Text / font scale | System font size | Not covered: RF-3. |
| Focus indicator | Ring (fields), accent highlight (lists) | Two-tone 2+1 px | Accent ring | Must differ from selection | Token: 2 px two-tone, ≥ 3:1 (WCAG 2.4.13). |
| Reduced motion / contrast detection | Reduce Motion, Increase Contrast, Reduce Transparency | Animations setting; contrast themes (`HighContrast`) | XDG Settings portal: `reduced-motion`, `contrast`, `color-scheme`, `accent-color` | Same portal + KWin animation speed | Read all of these at start-up and live. Respect the OS before our own setting. |
| Toast placement | In-app; no OS banner when frontmost | Bottom-right common | Bottom-centre | Passive, corner | Bottom-right, never over the focused pane's prompt (R1 §2.44). Deliberate deviation from GNOME. |

## 7. Topic research (summaries; detail and links in COMPETITOR_UX_ANALYSIS and USER_PAIN_POINTS)
- **High-density professional UIs.**
  - Tufte argues for minimising design ink, not data. NN/g's complex-application guidance: reduce clutter without reducing capability, through staged disclosure and secondary information shown in place.
  - Linear's redesigns moved toward *quieter* chrome so content dominates: dimmer navigation, consistent headers.
  - The lesson is that density comes from removing decoration, not from shrinking type. This is consistent with UI_SPEC §9 (no tiny text, no shadows between regions, borders as separators).
  - The Bloomberg UX pages could not be fetched (403).
- **Keyboard-first interaction.**
  - NN/g: accelerators are optional accelerants, never the only path. Teach them through menus with right-aligned shortcuts and contextual hints. Keep them consistent across platforms. Provide undo.
  - Raycast teaches shortcuts inside its action panel.
  - which-key shows named groups after a short delay. UI_SPEC's Leader has no delay, which is better for experts.
  - JetBrains lets a user assign a shortcut from the search result itself (Alt+Enter on an action).
  - Two adoptable ideas: show the binding on every box row, and "assign shortcut" from a box row.
- **Desktop window management.**
  - Off-screen restore and DPI-change bugs are endemic.
  - Windows 11 now restores window locations per monitor setup itself, which may fight app-level restore (RF-11).
  - Tiling WMs (sway/i3/Hyprland) ignore CSD requests, enforce tile sizes and float only parented dialogs. Every dialog needs a parent window and a small minimum size.
  - Wayland focus handoff needs XDG activation tokens, or GNOME shows "MyTerm is ready" banners for our own detached windows.
  - macOS 14+ uses cooperative activation (`yieldActivation`/`activate`).
- **Large data and virtualized lists.**
  - NN/g response-time limits: 0.1 s feels instant, 1 s keeps flow, 10 s loses attention.
  - Show nothing under 1 s, a skeleton for full-view loads, a determinate bar when size is known, and absolute progress (item name or count) when it is not.
  - ForkLift 4's 30k-file sync scan took about 40 s with no progress signal, a regression from under 1 s in v3.
  - Supports UI_SPEC §10: virtualised lists, results within one frame, skeleton rows, determinate transfers.
- **Cross-platform design systems.**
  - VS Code offers native and custom title bars (restart needed). The native path has had Linux bugs: menus, theme sync on GNOME, Wayland crashes.
  - Tabby's native frame overlaps its tab bar.
  - JetBrains moved its menus behind a hamburger in the New UI, offers three menu placements, and exiled the classic UI to a plugin, which broke under remote development.
  - Lesson: if two chrome modes exist, both are first-class test targets in VR (T3.3), not one tested and one tolerated.
- **Terminal accessibility (screen readers).** Detail in COMPETITOR_UX_ANALYSIS §13.
  - Windows Terminal with NVDA (UIA text provider, prompt navigation, announced search counts) is the most mature combination.
  - VS Code's Accessible View (the buffer as a document, jump by command) is the best pattern reference.
  - iTerm2 and Terminal.app with VoiceOver have open reading bugs. VoiceOver has no speech queue, so announcements cut each other off.
  - GPU terminals (Ghostty, Alacritty, WezTerm, kitty, Warp) are mostly inaccessible or partial.
  - This is direct evidence for owner decision O-1 and for the M02 bake-off gate.

## 8. Where the guidelines support UI_SPEC (no action)
| UI_SPEC rule | Supporting guidance |
|---|---|
| §6 terminal owns Ctrl/Alt; app uses Cmd / Ctrl+Shift; no Ctrl+Alt | Win32 keyboard guidance (Ctrl+Shift range; Ctrl+Alt = AltGr); Apple (avoid Control); Windows Terminal defaults |
| §6 no background focus moves | Apple Focus & Selection; GNOME focus-stealing prevention rationale; WCAG 3.2.1 |
| §2 no toolbar row | Apple: toolbar optional; GNOME: few header-bar controls |
| §3.10 almost no motion, 0 ms reduced | WCAG 2.3.3; KDE (instant transitions with animations off); Fluent "no motion" option |
| §9 opaque surfaces | Mica/Acrylic fall back to solid; Apple: glass never in the content layer |
| §9 glyph + text, not colour | Apple accessibility; Windows contrast themes replace hues |
| §18 24 px targets, non-drag routes, focus not covered | WCAG 2.5.8, 2.5.7, 2.4.12 |
| R1 §2.44 in-pane first, toasts for elsewhere | Apple notifications; KDE status changes; GNOME notifications |
| §10 cursor blink off | WCAG 2.2.2; KDE "no blinking except cursor" (we go further) |

## 9. Raise in design review
UI_SPEC is unchanged. Each item names the evidence and a proposal for the design review to accept, amend or reject. Priority: **H** affects P0 behaviour or a gate; **M** affects tokens or chrome; **L** is a watch item.

| # | Pri | UI_SPEC section | Conflict | Evidence | Proposal |
|---|---|---|---|---|---|
| RF-1 | H | §9 themes | Dark is the designed default (the near-black palette is the only final palette); the default appearance is not stated. Apple says follow the system rather than offer an app-level appearance switch. Legibility research favours dark-on-light for normal vision, increasingly at small sizes. | Apple HIG Dark Mode; NN/g "Dark Mode vs. Light Mode" (Piepenbrock et al. 2013); Cochrane CD013244 (no blue-light benefit) | Default appearance = **System**. Light and HC are first-class in the T3.1 screenshots and the T3.4 night-shift study. The terminal colour scheme stays independent of UI appearance. |
| RF-2 | M | §9 type ("11 px only in Compact for tags, badges, status bar") | Windows' type ramp sets a 12 epx regular minimum. | learn.microsoft.com Windows typography | On Windows, use a floor of 12 px (or 11 px semibold uppercase tags only, as an explicit exception). Design review to decide; the status-bar fixed widths may change. |
| RF-3 | H | §9 density table (fixed px), T3.3 matrix | Fixed row and control heights don't grow with OS text scaling (Windows 100–225 % text-only; GNOME Large Text / "don't hard-code sizes"; KDE "test at font size 14"; Apple about 200 %). | Windows text-scaling guidance; GNOME typography; KDE accessibility; Apple accessibility | Treat the density px values as values at text scale 1.0, scaling with the OS text factor (rows grow, never clip). Add text scale 150 %/200 % to the T3.3 VR matrix and the gallery. |
| RF-4 | H | §6, R1 §2.1 (bare Alt opens nothing; terminal owns F-keys; one `[=]` tree) | Windows expects bare-Alt keytips and access keys on all menu items, F6 pane cycling and F1 help. GNOME and KDE expect F10 menu and F9 side pane. KDE wants a real menubar above about 15 items. GNOME wants a short primary menu without Quit. | Win32 keyboard guidance; Windows access keys; keyboard accessibility (F6); GNOME menus + keyboard reference; KDE layout & navigation | Keep the terminal rule. (a) When focus is **outside** a terminal, honour F6/Shift+F6, F10 and Shift+F10/Menu key, F1. (b) Access-key mnemonics inside open menus on Win/Linux. (c) Optional real menubar row on Win/Linux (Ctrl+Shift+M is taken, so bind it via the menu/Leader). (d) The GNOME/KDE hamburger shows a curated top level with "All commands…" leading to the full tree. |
| RF-5 | M | §2 / R1 §2.1 title row, "Use native title bar" | GNOME Wayland can't provide server-side decorations (Mutter lacks xdg-decoration). Windows expects a 48 epx title bar with a search box, snap layouts on the maximise button, and inactive-state dimming. | GNOME Mutter issue / Discourse thread; Windows title-bar design; snap-layout docs | On GNOME Wayland the native option = toolkit CSD with portal `button-placement`. On Windows keep 34–38 px as a recorded deviation, but make snap layouts and inactive state gating checks in M04. |
| RF-6 | M | §9 "No blur/translucency/vibrancy" | macOS 26 Liquid Glass makes system-drawn menus, the menu bar, popovers and system sidebars translucent automatically. | Apple HIG Materials, Sidebars | Scope the rule to *MyTerm-drawn surfaces*. Accept system glass for native menus (users can set Reduce Transparency). Never use a system floating sidebar for the Sessions view. |
| RF-7 | H | R1 §2.44 "auto-dismiss … never for errors", max 3 toasts | After a VPN flap, 50 tabs produce 50 sticky errors: an alert storm. SRE and PagerDuty guidance is dedupe, group and keep it actionable. Windows and Apple ask to retract stale notifications. | Google SRE book ch. 6; PagerDuty alert fatigue; Windows notification UX | Group same-cause events into one toast with a count ("12 sessions disconnected · Reconnect non-PROD"). An error toast **auto-resolves** when its condition clears (the history entry stays). Respect OS Do Not Disturb / Focus. |
| RF-8 | M | §6 box on `Cmd+K` (DES-003 C1) | Known risk, new evidence. Cmd+K = clear in Terminal.app, iTerm2, Ghostty and VS Code's terminal. In Raycast ⌘K is the *action panel on the selected result*. | Ghostty discussion #15302; VS Code terminal docs; Raycast manual (action panel) | Keep C1, with the measurement the review set. Additionally, a second `Cmd+K` / `Ctrl+Shift+K` while the box is open opens an **action panel for the selected row** (Connect in split, Open Files, Copy as ssh, Diagnostics), so the chord has one mental model. A one-time hint on the first ⌘K in a terminal: "Clear is ⌘⇧K". |
| RF-9 | L | §3.10 motion ≤ 120 ms | NN/g says 200–300 ms for larger spatial changes aids orientation, and Windows motion runs 167–333 ms. The spec is stricter. Expert complaints (macOS Spaces, AeroSpace's no-animation rationale) support the strict cap. | NN/g animation duration; Windows motion; Apple Community Spaces threads; AeroSpace README | Keep the cap. Add **static orientation cues** where motion would have carried meaning: detach, move tab to window, new split. A one-shot outline on the moved item that clears on the next input, not on a timer, so idle stays at zero frames. |
| RF-10 | L | §2 Compact chrome default below 1440×800 (rail → menu button, sidebar overlay) | JetBrains' New UI backlash (menus behind a hamburger, less visible tooling) shows that pared-down defaults imposed on heavy users cause lasting resentment. 1366×768 corporate laptops would all get Compact. | Techzine on JetBrains New UI; Classic UI plugin download counts (search summary) | Measure in T3.1/T3.4: Compact vs Full at 1366×768 with migrants. Consider keeping the 40 px rail visible in Compact when width ≥ 1280. |
| RF-11 | L | §2 "workspaces remember monitor placement" | Windows 11 restores window locations per monitor setup itself, so app restore may fight it. | Windows 11 setting (search summary) | Key saved placement on a monitor-setup fingerprint; clamp to work areas; defer to the OS when its setting is on and the fingerprint matches. |

**Evidence for an open item (not a conflict): O-1 screen-reader scope.**
- GPU-rendered terminals are mostly inaccessible.
- VoiceOver has no speech queue, and the blind author of Ghostty's tracking discussion reports that most VoiceOver users avoid Terminal.app.
- NVDA can hang on output floods.
- VS Code's Accessible View had to add "preserve cursor position" in 2026.

The renderer's accessibility path (UIA / NSAccessibility / AT-SPI, polite coalesced announcements, an accessible buffer view that keeps the review position) is therefore a stack-choosing criterion, as both design reviews already say. Recommend deciding O-1 before the M02 gate closes.
