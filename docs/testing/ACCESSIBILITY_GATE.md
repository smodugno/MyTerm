# Accessibility gate (UI_SPEC §12)

Pass/fail gate for screen readers. It is part of the M02 bake-off gate and of every release gate.
Scope for v1.0 per platform is owner decision O-1 (still open). Until O-1 is decided, the
Windows (NVDA) and Linux (Orca) runs are recorded as **pending per O-1** (features.toml TERM-013
acceptance 2); the macOS VoiceOver run is part of the narrower reading.

## Implementation under test (TERM-013, 2026-12-23)

- **Accessible buffer view**: the terminal pane element (`apps/desktop/src/terminal_view.rs`,
  `div().id("terminal")`) has `Role::Terminal`, an `aria_label` naming the session
  (`Terminal: <title>`) and an `aria_value` with the visible screen text built by
  `apps/desktop/src/a11y.rs::buffer_text` (grid padding and blank edges trimmed, tail capped at
  16 384 chars). The text is built only while `window.is_a11y_active()` is true.
- **Coalesced polite announcements**: when the accessible buffer changes after the baseline, a
  one-shot timer (`ANNOUNCE_INTERVAL` = 500 ms) is armed. On expiry the delta since the last
  announcement (append, in-place redraw or scroll) is flushed as one `Role::Status` synthetic child
  with `Live::Polite`, `label` and `value` both set to the announced text, and a node id derived
  from a fresh sequence number (so identical repeated output is announced again). No timer is
  armed and no notification or frame is produced while there is no new output.
- **Password and passphrase cards (REG-029)**: `SecureInput` (`apps/desktop/src/secure_input.rs`)
  is `Role::PasswordInput`, labelled by its placeholder ("Password", "Passphrase", fallback
  "Password" for empty-placeholder no-echo prompts), with `aria_value` set **only** to
  `masked_value(n)` (one bullet per character, capped at 64). The typed secret is never passed to
  any accessibility attribute, and `EntityInputHandler::text_for_range` still returns `None`.
- **Sign-in cards**: the card wrapper (`id("auth-card")`) is a `Role::Group` named with the card
  heading ("New host key", "Password", "Key passphrase", "Sign-in question", "Send stored
  password?", "Sign in to the proxy?", and the hard-stop titles such as "Host key changed: not
  connecting"). Card buttons (`Workspace::button_kind`) are `Role::Button` with `aria_label`; the
  "Remember this password" row is already a `Role::CheckBox` with `aria_toggled`.

## Scripted pass/fail protocol

Run each task with the platform screen reader connected to a debug build. Record Pass or Fail per
step and paste the steps that failed into the ticket. Do not edit the steps per platform: the
expected announcements below are the contract.

### Task 1: read the last command's output

1. Open a local shell (or a lab SSH session) and run `printf 'alpha\nbeta\ngamma\n'` (or
   `ls` on a folder with known names). Wait for the prompt to return.
2. Move the screen reader to the terminal pane (VO: VO+Right/Left to the terminal area; NVDA:
   browse/focus mode to the terminal document; Orca: flat review to the terminal).
3. **Pass** if the accessible terminal buffer exposes the visible lines including `alpha`,
   `beta` and `gamma`, and moving line by line reads them in order without reading stale grid
   padding or empty trailing rows. The pane must be discoverable by the session name
   (`Terminal: <title>`).
4. With the pointer/focus on the terminal, run `echo screen-reader-check` in **another** way
   (type it and press Enter). **Pass** if a single polite announcement is heard with the new
   output (`echo screen-reader-check` / `screen-reader-check`), coalesced (not one announcement
   per chunk), within about one second.
5. While the program is idle (leave the shell at the prompt, blink off), observe that no
   repeated announcement or cursor chatter is heard.

### Task 2: answer an in-pane password card

1. Open a built-in-engine SSH session to a lab host whose saved credential is not stored (so the
   password card appears), or use the in-pane password card of a lab jump host. Keep the card on
   screen.
2. Move the screen reader to the card. **Pass** if it is reachable as a named group whose name is
   `Password` (or `Key passphrase` for a key with a passphrase), the password field is announced
   as a password field labelled `Password` (or `Passphrase`), and the card's buttons are
   announced as buttons ("Sign in", "Cancel").
3. Type a short test password into the field. **Pass** if the screen reader reports only the
   mask (bullets as the accessible value), never the typed characters. Use a screen reader's
   "copy accessible value" / object inspector to verify the accessible value is only bullet
   characters and contains no plaintext.
4. Submit with the "Sign in" button (Enter or activate the button) and **Pass** if the session
   signs in without any focus trap in the card.

### Task 3: respond to a changed-host-key card

1. On a lab host, connect once and save the host key (Trust and save). Then change the server key
   (re-generate host keys on the lab VM) and reconnect to the same built-in-engine session.
2. **Pass** if the hard-stop card is reachable as a group named
   `Host key changed: not connecting`, its body exposes the expected and presented fingerprints,
   and its only action is announced as the "Disconnect" button.
3. Navigate to Disconnect (Tab, then Enter/Space) and **Pass** if the card closes/tab closes and
   nothing was sent to the host. No default trust action may exist.

## Current results

| Platform | Screen reader | Tasks | Result | Date |
|---|---|---|---|---|
| macOS | VoiceOver | 1-3 | **Pending** — no macOS host available in this environment; scripted run not yet performed | 2026-12-23 |
| Windows | NVDA | 1-3 | **Pending per O-1** — O-1 unresolved; scripted run not yet performed | 2026-12-23 |
| Linux | Orca | 1-3 | **Pending per O-1** — O-1 unresolved; scripted run not yet performed | 2026-12-23 |

## Automated coverage relied on before the on-system run

- `apps/desktop/src/a11y.rs` unit tests: buffer trimming/tail cap, output delta across append,
  in-place redraw and scroll, coalescing into one announcement, baseline, repeat announcement
  sequence numbers and reset.
- `apps/desktop/src/terminal_view.rs` `a11y_tests`: source invariants for `Role::Terminal`,
  `aria_label`/`aria_value`, `Role::Status` + `Live::Polite` synthetic child and
  buffer-only-when-active; coalesced one-shot timer with `advance_clock`; idle pane arms no
  timer and draws 0 frames. (The headless GPUI test platform has no accessibility bridge, so the
  bridge-active path is exercised through `TerminalView::a11y_frame`.)
- `apps/desktop/src/secure_input.rs` tests: accessible mask only, no canary/plaintext in
  accessibility attributes, `text_for_range` still `None`.
- `apps/desktop/src/auth_card.rs` tests: named card group titles, checkbox role, labelled buttons
  through `Workspace::button_kind`.
