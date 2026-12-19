# MyTerm design principles

Card T3.0 · version 1.0 · 2026-11-27 · status: **proposed** (for design review alongside T3.1)

**What these principles are for.** They resolve trade-offs that the spec does not settle. They restate the *reasons* behind UI_SPEC v1.1; they do not override it. Each principle cites its evidence and the UI_SPEC section it supports. Evidence IDs refer to [USER_PAIN_POINTS.md](USER_PAIN_POINTS.md) (PP-xx), [COMPETITOR_UX_ANALYSIS.md](COMPETITOR_UX_ANALYSIS.md) and [DESIGN_RESEARCH.md](DESIGN_RESEARCH.md). Full URLs are in [REFERENCE_SOURCES.md](REFERENCE_SOURCES.md). Where research pulls against the spec, the item is marked **→RF-n** and waits for design review ([DESIGN_RESEARCH §9](DESIGN_RESEARCH.md#9-raise-in-design-review)).

**Order of precedence when principles conflict:** P-3/P-4 (safety) > P-12 (access) > P-2 (focus) > P-1 (keyboard) > P-7 (speed) > the rest.

---

### P-1 The terminal owns the keyboard; the app asks politely
When a terminal has focus, every key a shell, editor or network CLI could use reaches it. The app lives in a modifier space the terminal doesn't use, plus a Leader layer. Outside a terminal, ordinary desktop shortcuts and platform conventions apply.
- **Evidence:**
  - VS Code took Ctrl+K from the terminal and broke nano and readline (PP-05, vscode#93005).
  - VS Code had to document skip-shell, chord and mnemonic routing.
  - Win32 guidance recommends the Ctrl+Shift range and forbids Ctrl+Alt (AltGr).
  - Windows Terminal and GNOME Terminal use Ctrl+Shift.
  - Apple says to avoid Control.
  - Ghostty's key tables and Linear's two-key "go" sequences show prefix layers are learnable.
- **Supports:** UI_SPEC §6 (keyboard model, Leader, presets), R1 §4.1.
- **Check:** the Keyboard settings page flags any binding that shadows a control sequence. Replay test: every Ctrl/Alt letter reaches a remote `cat -v`.
- **Tension:** platform F6/F10/Alt-keytip conventions outside the terminal (→RF-4). Cmd+K means clear in macOS terminals (→RF-8).

### P-2 The next keystroke's destination is always visible and never changes behind your back
Only the user moves focus. Overlays restore focus exactly. A cold glance answers "where will my typing go?"
- **Evidence:**
  - VS Code focus theft sent Ctrl+C to the wrong process (vscode#278571).
  - Typing passwords into the wrong window (PP-01).
  - GNOME's focus-stealing prevention rationale.
  - Apple: don't move focus without user action.
  - A Termius update popup interrupted typing (PP-04).
- **Supports:** UI_SPEC §6 (focus invariant, Esc never leaves a terminal), §2 (overlays never resize a terminal), R1 §2.3 (hollow cursor, "keyboard: sidebar"), §18 (focus never covered).
- **Check:** the automated invariant test (no background event changes focus). R1 risk R1 cold-glance test (≥ 95 % correct, < 1 s). Wrong-pane keystroke instrumentation.
- **Implementation note:** user-initiated activation of detached windows must use the OS handoff (XDG activation tokens, macOS cooperative activation, Windows foreground rules). Otherwise we break our own requests.

### P-3 Identity before action
Every remote surface states, in text and in form, which identity it acts on: user, host, hop chain, environment and confidence. Nothing infers its target from "whatever tab is current".
- **Evidence:**
  - GitLab 2017 wrong-host deletion; its fix was making the host obvious (PP-01).
  - MobaXterm's file panel losing the host after hops (PP-02).
  - AWS Console per-account colour banners (2025, *summary*).
  - Termius status dots.
  - Okabe–Ito colours with glyphs and text tags, because colour alone fails for colour-blind users (UI_SPEC §9).
- **Supports:** UI_SPEC §3.4 (identity strip), §3.5 (Files bound to connection), §5 (PROD by form), §17 (band, hop chains, label plates), §4 (local-pane collapse rules).
- **Check:** R1 risk R2 identity-confidence tests. Safety task "name a pane's host and environment at a glance" (§19), also under greyscale and deuteranopia filters.

### P-4 Friction exactly where damage is irreversible, and nowhere else
Deliberate steps (floors) guard destructive, multi-host and trust-changing acts. Everything else is as short as possible (ceilings). Confirmations name the object and host; the safe button is the default.
- **Evidence:**
  - AWS S3 2017 and Joyent 2014: one input, huge blast radius; the fix was guardrails in tooling (PP-03).
  - Termius broadcast is unguarded.
  - "Every page should be actionable" (Google SRE book) argues against confirmations with no specifics.
  - Prompt fatigue is R1 risk R3.
- **Supports:** UI_SPEC §3.9 (Run-on-N, canary), §5 (PROD defaults, input lock, no dangerous-command interceptor), §11 (ceilings and floors, replay test), §15 (nothing connects on paste).
- **Check:** the §11 gate, where Enter and primary-chord replay against every safety flow must fail to bypass a floor.

### P-5 Search first, with results you can predict
One box finds tabs, sessions, actions, tunnels, snippets and settings. Results come in fixed groups, so the kind of thing on row 1 is known before reading it. Exact aliases beat fuzzy matches. An open session is focused, never duplicated.
- **Evidence:**
  - Raycast: strict alias tier, favourites section, action panel per result.
  - JetBrains Search Everywhere: scopes, synonyms, assign a shortcut from a result.
  - Linear's command menu.
  - Ghostty's palette runs every action.
  - Obsidian shows recent items before typing.
  - VS Code's narrow palette truncates (vscode#85374, PP-16).
  - NN/g response-time limits (0.1 s feels instant).
- **Supports:** UI_SPEC §3.2 (the box, fixed groups), §15 (paste-to-connect), §11 ("find 1 of 10k" ceiling 3, ≤ 6 chars), §10 (results within one frame).
- **Proposed additions** (not conflicts):
  - user aliases and synonyms shared with settings search;
  - truncate hosts and paths in the middle, not the end;
  - an action panel on the selected row (→RF-8).

### P-6 Stillness: nothing moves, blinks or wakes unless the user did something
The interface is idle when the user is idle: zero frames, zero UI wakeups. Motion is brief, user-triggered and cancellable by the next key. Background events change a glyph and text in one step.
- **Evidence:**
  - Cursor blink cost 13 % idle CPU in VS Code (vscode#22900).
  - Expert complaints about macOS Spaces animation; AeroSpace's no-animation rationale (PP-13).
  - WCAG 2.2.2 and 2.3.3 (vestibular harm).
  - KDE: no blinking except the cursor.
  - NN/g: long animations feel like a drag.
- **Supports:** UI_SPEC §3.10 (≤ 120 ms, 0 ms reduced), §10 (zero idle wakeups, blink off, no clock), §17.5 (stillness as identity), DES-003 C4.
- **Check:** the perf suite asserts no frames after an animation ends and no wakeups at idle with 100 tabs.
- **Tension:** orientation after spatial changes → static cues rather than motion (→RF-9).

### P-7 Fast under load, measured at the tail
Responsiveness is judged at p99/p99.9 with other tabs busy, not at the idle median. Ctrl+C always gets through.
- **Evidence:**
  - Dan Luu: tail latency grows under load for every terminal; one took more than 10 minutes to recover after ^C.
  - Fatin: jitter up to 63 ms; latency affects typing below conscious awareness.
  - Warp needed 5–10 s to reach a usable prompt.
  - Ghostty has Wayland typing-lag regressions.
  - ForkLift's 40 s scan with no progress (PP-11, PP-14).
- **Supports:** UI_SPEC §10, §20 (never-exceed ceilings on the slowest machine), cold tabs, virtualised lists, PERFORMANCE_BUDGET.
- **Check:** keypress-to-photon p99.9 while a neighbouring tab floods output. ^C-to-quiet time. Restore time for a 100-tab cold workspace. A regression budget per element (R9).

### P-8 Interrupt only for what happened elsewhere, only when actionable, and only once
Things about the focused pane appear in the pane. Toasts are for other tabs, carry an action, never take focus and never cover the focused element. Repeats are grouped. History lives in the notification centre.
- **Evidence:**
  - Mark et al. (CHI 2005/2008): interruptions raise stress and fragment work.
  - SRE book and PagerDuty: actionable only, deduplicate.
  - Apple, KDE and Windows: show in-app state when in the foreground and retract stale notifications.
  - Cyberduck prompts attached to hidden windows (PP-04, PP-12).
- **Supports:** R1 §2.44 (toast policy, live regions), §2 (docks never auto-open), §18 (toasts never cover the focus), §3.6 (prompts in-pane).
- **Tension:** errors that never auto-dismiss can create a storm after a network flap → group and auto-resolve (→RF-7).

### P-9 Classic first; enhancements are opt-in, removable and leave no residue, locally or remotely
The default is a terminal that behaves like a terminal. Blocks, AI, monitoring, highlighting and shell integration are offered, never imposed. Turning one off removes every affordance. Nothing is installed or written on a remote host except by an explicit user action, with a remembered per-host "never" (default never for PROD).
- **Evidence:**
  - Warp: input editor, undisableable blocks, AI buttons visible with AI off (PP-06, PP-09).
  - The JetBrains AI widget survives disabling.
  - Copilot's icon came back after uninstall.
  - VS Code and Warp remote agents fail on old glibc and leak memory (PP-07).
  - Warp's per-host "never install" list is the good counter-pattern.
- **Supports:** UI_SPEC §16 (classic stream + marks default), §8 P2 ("optional AI: no affordances at all when off"), §5 (monitoring/AI off unless opted in per folder), §4 (no automatic re-collapse).
- **Proposed hardening:** the "no remote footprint without explicit action" sentence isn't yet explicit in UI_SPEC. Offered to design review as a clarification, not a conflict.

### P-10 Local, plain, exportable; no account, no lock-in
The user's data is files they can read, diff, version and take elsewhere. Telemetry is off and verifiably so. No feature requires an account.
- **Evidence:**
  - Warp's login wall (#900) and its reversal.
  - Termius data loss and no export.
  - Arc's sunset with an account-bound migration path, and its own post-mortem (PP-08).
  - Obsidian's files-as-truth model.
  - MobaXterm and Termius paywalls (PP-21).
- **Supports:** UI_SPEC §7 (TOML linked folders, no secrets in files, export in v1.0), R1 §2.45 (no account, telemetry off), UI_MANDATE_REVIEW §27 ("Where is my data?").
- **Check:** clean-install task with the network blocked. Export → re-import round trip is lossless.

### P-11 Native where the OS has an opinion; consistent where the work has one
Window controls, menus, scaling, focus rings, reduced-motion, contrast and appearance settings follow each OS. The work surface (identity strip, keyboard model, safety behaviour, colour rules) is identical everywhere, so a cross-platform engineer is never surprised.
- **Evidence:**
  - Apple menu and View/Window requirements.
  - Windows snap layouts and Per-Monitor-V2 DPI.
  - GNOME has no SSD on Wayland.
  - KDE wants a menubar above about 15 items.
  - Windows contrast themes use system colours.
  - The XDG portal exposes reduced motion, contrast and colour scheme.
  - Native title-bar paths in VS Code and Tabby were buggy because they were second-class.
  - The JetBrains Classic UI was moved to a plugin and then broke under remote development (DESIGN_RESEARCH §1–6, PP-20).
- **Supports:** UI_SPEC §2 (native title bar option, monitor placement, never off-screen), §6 (app modifier per platform, presets), §9 (platform UI font), R1 §2.1 (native menus).
- **Check:** T3.3 VR on all three OSes with both title-bar modes.
- **Tensions:** →RF-1 appearance default, →RF-2 Windows 12 px floor, →RF-3 text scaling, →RF-4 menus, →RF-5 title bar, →RF-6 Liquid Glass, →RF-11 Windows window restore.

### P-12 Accessibility is a release gate, not a theme
The core flows (read the last output, answer an auth card, respond to a changed host key) work with VoiceOver, NVDA and Orca. Contrast, target size, non-drag routes and focus visibility are machine-checked.
- **Evidence:**
  - GPU terminals mostly expose nothing to assistive tech.
  - VoiceOver announcements interrupt each other.
  - NVDA hangs on output floods.
  - VS Code had to add "preserve review position" (2026).
  - Windows Terminal + NVDA and VS Code's Accessible View show what works.
  - WCAG 2.2: 2.4.11–13, 2.5.7, 2.5.8, 3.3.8 (paste allowed in auth).
  - WCAG2ICT maps px to platform units (COMPETITOR_UX_ANALYSIS §13, PP-19).
- **Supports:** UI_SPEC §12 (pass/fail gate), §18 (WCAG 2.2 additions), §9 (contrast ≥ 7:1 / 4.5:1 / 3:1, glyph shapes).
- **Proposed additions:**
  - polite, coalesced announcements from the real buffer;
  - an accessible buffer view that keeps its position;
  - "silence until prompt";
  - auth fields that accept paste and password managers (WCAG 3.3.8).
- **Open:** O-1 scope; evidence says decide before the M02 gate.

---

## Traceability
| UI_SPEC section | Principles |
|---|---|
| §2 Layout, chrome dial | P-2, P-6, P-11 |
| §3.2 the box / §15 paste-to-connect | P-5, P-4 |
| §3.3 Open view | P-5 (and PP-15) |
| §3.4–3.5 identity strip, Files binding / §17 identity | P-3 |
| §3.6 auth broker | P-2, P-8 |
| §3.9 / §5 / §11 safety | P-4, P-3 |
| §3.10 motion / §10 performance / §20 budgets | P-6, P-7 |
| §6 keyboard | P-1, P-2 |
| §7 storage | P-10 |
| §8 tiers (AI, safe save) | P-9, P-4 |
| §9 tokens / §18 WCAG / §12 a11y gate | P-12, P-11, P-3 |
| §14 presets | P-11 (optional meta-features; Arc adoption data) |
| §16 command blocks | P-9 |
