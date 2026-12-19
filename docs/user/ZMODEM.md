# ZMODEM: `sz` and `rz` in the terminal

MyTerm can move files through the terminal itself with ZMODEM, the protocol of the `sz` (send) and `rz` (receive)
programs from lrzsz. It works wherever you have a shell: SSH (both engines, also through jump hosts), telnet, serial
consoles and local shells on macOS and Linux. No SFTP server is needed.

## Download a file from the server

1. On the server run `sz file1 [file2 …]`.
2. A card appears at the bottom of the pane: "the remote program wants to send files", with the folder it will save
   into (your Downloads folder; **Folder…** picks another one).
3. Click **Receive** (on a PROD session: click it again after a moment). **Decline** or Esc tells `sz` to stop.
4. A strip shows the current file, bytes and speed. When it ends, the card lists each file with where it was saved and
   its SHA-256 (**Copy list** copies them; **Show folder** opens the folder). **Close** hides it (Esc stays with the terminal).

## Upload files to the server

1. On the server `cd` to the target folder and run `rz` (add `-y` to let it replace files that exist there; without it
   `rz` skips them and the summary says so).
2. On the card click **Choose files…**, pick the files, check the list, then **Send** (on PROD: twice).

## Safety

- Nothing is written or read before you accept. A header that is only printed (for example `cat` of a log that contains
  one) is not offered: anything else appearing in the pane withdraws the card. While a full-screen program (pager,
  editor) is shown, no offer is made.
- Names come from the remote end and are made safe: only the last part of a path, no control, zero-width or
  direction-changing characters, no names Windows reserves for devices, no leading dot, at most 200 bytes.
- An existing file is never replaced: the new one is saved as `name (1).ext`, `name (2).ext`, …
- Files are written to a hidden temporary file and only moved into place when complete; a cancelled or failed transfer
  leaves nothing. Saved files are marked as downloaded (macOS quarantine, Windows "Mark of the Web") and are never
  executable.
- At most 1000 files per transfer, each up to 4 GiB (the protocol's limit).
- The SHA-256 is of what arrived: it shows the file is intact, not who made it.
- While a transfer runs, what you type is not sent (it would corrupt the transfer); Ctrl+C cancels.
- Uploads escape the bytes that `ssh` (`~` after a new line) and `telnet` (`^]`) would take as commands, so a client in
  the chain can't act on file contents. If an upload fails anyway, the next upload in that pane escapes every control
  character (slower, but passes through more devices).

## Limits

- ZMODEM only. XMODEM and YMODEM have no way to announce themselves and need explicit commands (planned).
- Local shells on Windows: not available (Windows' console layer doesn't let MyTerm see the output first). SSH,
  telnet and serial sessions on Windows work.
- tmux and screen in between usually break ZMODEM; if nothing answers after you accept, the card says so.
- Telnet: works when the server passes 8-bit data; not yet verified against real telnet servers.
