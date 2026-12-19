# Show remote X11 programs (X11 forwarding)

Turn on **X11 forwarding** in a session's Advanced settings to open graphical programs on the server (`xclock`, `xterm`,
`virt-manager`, `wireshark`…) as windows on this computer. It works with both SSH engines.

## What you need

- **A local X server.** macOS: [XQuartz](https://www.xquartz.org). Right after installing it, start XQuartz once (the
  pane offers **Start XQuartz**, also in the palette) and reconnect, or log out and back in.
  Windows: VcXsrv, X410 or another X server listening on `localhost:0`. Linux: your desktop session already has one
  (Xorg, or XWayland under Wayland); inside WSL, WSLg. A native Windows MyTerm can't reach WSLg's X server.
- **On the server:** `X11Forwarding yes` in `sshd_config` and the `xauth` program installed.
- **For untrusted forwarding (the default):** the `xauth` program on this computer too (XQuartz and Linux desktops
  include it; on Windows look for `xauth.exe` in the VcXsrv folder).

When no X server is found the session still connects; the pane says why X11 isn't forwarded. On macOS, when `DISPLAY`
isn't set (before your first login after installing XQuartz), MyTerm uses the lowest `/tmp/.X11-unix/X<n>` that is a
socket you own and that answers; another user's socket is never used. With system OpenSSH that socket is reached the
same way as `DISPLAY=:0` in a shell would (OpenSSH has no owner check of its own).

## Untrusted or trusted

- **Untrusted (default)**: remote programs are limited by the X SECURITY extension: they can't read other windows,
  your keystrokes or the screen. Some programs (OpenGL, some toolkits, clipboard managers) only work trusted. New X
  windows can open for 20 minutes after you connect; reconnect the tab to renew. If `xauth` isn't available, X11 is
  **not** forwarded (never silently trusted).
- **Trusted**: remote programs get the same access to your display as local ones. Use it only for hosts you trust.
  Turning it on for a PROD session asks for a second Save.

Sessions saved by earlier versions with X11 forwarding on are untrusted now. With the system OpenSSH engine they may
have been trusted before, because some distributions (Debian, Ubuntu) default `ForwardX11Trusted` to `yes`.

## What MyTerm checks

- Built-in engine: the server gets a random cookie, never the real one. Each X connection from the server must present
  that cookie in its first packet before MyTerm even connects to your X server; then the real cookie (from your
  Xauthority file, or the one `xauth` generated) is sent instead. X connections the server opens without being asked,
  after the shell has ended, or beyond 32 at a time are refused. A Unix X socket owned by another user is refused.
- System OpenSSH: MyTerm passes `-o ForwardX11=yes -o ForwardX11Trusted=yes|no` and `DISPLAY`; each mode gets its own
  shared connection, so an untrusted tab never rides a trusted one.

Tested end to end on Linux in CI: both engines against a real OpenSSH server and a real Xvfb display, untrusted and
trusted (untrusted clients can't see the XTEST extension there; trusted ones can).

Not verified yet: XQuartz, VcXsrv, X410, WSLg and Linux desktop X servers by hand; whether each of them enforces the
SECURITY extension for untrusted clients; macOS and Windows as the client; the system OpenSSH engine on Windows. An X
server that resets when its last program exits (a bare `Xvfb` or `Xephyr` without `-noreset`) forgets untrusted
cookies; desktop X servers don't do that.
