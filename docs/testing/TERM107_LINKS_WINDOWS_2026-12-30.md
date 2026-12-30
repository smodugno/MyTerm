# TERM-107 plain links, manual UI check on Windows, 2026-12-30

Build: branch `feat/term-107-file-paths` at `45e69a66` (now extended on `feat/term-107-file-paths` / `6c66b141` and further for the frame measurements), release build (`cargo build --release -p myterm-desktop`), release binary `target/release/myterm.exe` used for the GPUI measurement; manual UI check used demo mode (`myterm_DEMO=1`) and a local PowerShell pane (129 × 39), window about 1314 × 865 px.

Machine: Windows 11 Pro, version 10.0.26300.0, screen scale 1.

Frame measurements on this machine (added 2026-12-30, closing the frame-budget gap for the points required here):

- Terminal-side frame work (headless ignored test `cargo test -p myterm-terminal --test plain_link_frame -- --ignored --nocapture`): 3299 frames, p50 1.659 ms, p99 2.848 ms, max 33.600 ms, 0.12 % of frames > 16.7 ms. Budget target is p99 <= 8.3 ms.
- GPUI real frame build+submit (`target/release/myterm.exe` with `ZED_MEASUREMENTS=1`, local pane running a command that printed 1000 lines each containing a URL, a Windows absolute path, an IPv4 address and an IPv6 address; stderr saved to `target/frame.log`; parsed with `scripts/perf/frame-build-submit.ps1`, default skip 20): 298 frames, p50 2.979 ms, p99 4.140 ms, max 4.941 ms, 0.00 % of frames > 16.7 ms.

Test text printed in a local PowerShell pane:

```powershell
Write-Host 'https://example.com/docs/guide C:\Users\simone\notes.txt 192.0.2.10:8080 [2001:db8::1]:443'; Write-Host ('https://example.com/very/long/path/' + ('segment-' * 20) + 'end?x=1')
```

The second line wraps onto two rows. The links were activated with Ctrl+click (the Windows gesture).

| Check | Result |
|---|---|
| Ctrl+click a plain `https://` URL | Card "Open this web address?" with the full address, body "It was found in the text; the program didn't mark it as a link. It opens in your browser:" and hint "Enter: open · C: copy address · Esc: cancel". The browser was not opened. |
| Plain click on a plain URL | No card, nothing opened; just a text selection. |
| Ctrl+click a Windows absolute path (`C:\Users\simone\notes.txt`) | Card "Show this file in the file manager?" with the full path and hint "Enter: show · C: copy address · Esc: cancel". Enter was not pressed, so no file-manager window was opened. |
| Ctrl+click an IPv4 address (`192.0.2.10:8080`) | Copy-first card "Copy this address"; target shown is `192.0.2.10` (the port stays outside the link); hint "C: copy address · O: open with the system handler · Esc: close". |
| Ctrl+click a bracketed IPv6 address (`[2001:db8::1]:443`) | Copy-first card "Copy this address", target `2001:db8::1`. Pressing C closed the card, showed "Link address copied", and the Windows clipboard held `2001:db8::1`. |
| Long URL wrapped over two rows | Ctrl+click on the first row and Ctrl+click on the second row both open the card with the same complete address, including all `segment-` pieces and `end?x=1`. The card wraps the target over four lines. |
| Themes: light (default), dark ("Theme: dark" in the command palette), high contrast ("Theme: high contrast" in the command palette) | The link card stayed readable in all three: raised card background, border and target text were distinct from the terminal behind it. The light theme was used for the path, IPv4 and IPv6 checks; the URL card was checked again in dark and high contrast. |
| Hover underline and link plate ("Ctrl+click to open") | **Not verified by hand in this run.** The computer-control input available here could not leave the real pointer hovering over the terminal without a button pressed: moves without a click only drew the tool's own overlay cursor, and clicks opened the card directly. These two items are covered by the existing headless tests (`plain_link_tests`, `hover_plain` plate tests), not by this manual check. |
| Enter to open the URL in the browser, Enter to reveal the path, opening an IP with the system handler | Not done on purpose (would start external programs). |
| Remote pane path refusal, OSC 8 links, macOS and Linux | Not part of this manual run. |
