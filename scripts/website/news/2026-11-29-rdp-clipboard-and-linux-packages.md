---
title: Copy and paste in RDP tabs, and Linux packages that run on more systems
slug: rdp-clipboard-and-linux-packages
publish: 2026-11-29
kind: announcement
summary: Text and files now cross between your computer and an RDP tab in both directions. Plus fixes for Linux packages and the High contrast theme.
---

This work is in review and testing; it reaches the next preview build when the reviews are through. First what is new, then what was fixed.

## Added

### Copy and paste text in RDP tabs

Text now goes both ways between your computer and the remote session ([501154b](https://github.com/smodugno/MyTerm/commit/501154b)).

- Copy on your Mac or PC, click into the remote desktop and paste. On macOS **⌘C, ⌘X and ⌘V** work in the remote session too; they are sent as Ctrl+C/X/V, as Microsoft's own Mac client does.
- Copy in the remote session and paste on your computer.
- Your text goes over only when the remote asks for it while that tab has your keyboard; up to 1 MB, never cut.
- A remote that copies something on its own can't replace your clipboard: text reaches it only right after you used the tab. Otherwise **Copy remote text** appears in the tab's strip.
- On production (PROD) hosts your text goes over only when you paste, and pasting several lines needs a second press.

Checked by hand against Windows Server 2022.

### Copy files to and from RDP tabs

Files work too, in both directions ([e3b3dd9](https://github.com/smodugno/MyTerm/commit/e3b3dd9), [caf639c](https://github.com/smodugno/MyTerm/commit/caf639c)).

- **From your computer:** copy files in Finder or Explorer and press ⌘V or Ctrl+V in a remote folder. You can also drop files on the remote desktop or use **Send files…**. Files are taken off the remote clipboard when you leave the tab.
- **From the remote:** copy files there, and small copies (up to 256 MB and 200 files) come to your clipboard, ready to paste in Finder or Explorer. Larger copies wait for **Copy to clipboard** or **Save remote files…**.
- Nothing is ever overwritten: a file that already exists gets a new name such as "report (1).pdf". Dangerous names are skipped and listed. Saved files are marked as downloaded, as a browser would.
- Not for PROD hosts. Folders are not copied yet.

Checked against Windows Server 2022: two files each way arrived byte for byte.

### RDP in a tab from the Linux packages

The `.deb`, `.rpm` and AppImage now include the RDP helper, so RDP in a tab works right after installing ([65b0e65](https://github.com/smodugno/MyTerm/commit/65b0e65)). On a computer with no RDP client of its own (no Remmina or FreeRDP), RDP sessions open in a MyTerm tab instead of showing an error ([1a71b27](https://github.com/smodugno/MyTerm/commit/1a71b27)).

## Fixed

- **Linux packages on older systems.** The `.rpm` didn't install on Rocky Linux 9, because the program needed a newer C library than RHEL 9, Debian 12 or Ubuntu 22.04 have. It is now built for those systems and newer, and the build checks it ([388e297](https://github.com/smodugno/MyTerm/commit/388e297)). Checked on Rocky Linux 9.9: it installs and starts.
- **The portable Linux archive on a fresh Ubuntu desktop.** The `.tar.gz` didn't start because two small keyboard libraries are missing on a normal Ubuntu install. The archive and the AppImage now carry them ([e2d7a8a](https://github.com/smodugno/MyTerm/commit/e2d7a8a)).
- **White text in the High contrast theme.** Terminal text in pure white was drawn black on black, so commands and most output disappeared. Found on Linux; it affected every system ([c1e37f6](https://github.com/smodugno/MyTerm/commit/c1e37f6)).
- **Two clipboard fixes found while testing:** a stale "files on the remote clipboard" note, and Save breaking a copy to the clipboard that was still running ([0ee3695](https://github.com/smodugno/MyTerm/commit/0ee3695), [caf639c](https://github.com/smodugno/MyTerm/commit/caf639c)).

## Not tested yet

Copying files from a Windows session and pasting them in Finder, copy and paste with xrdp and GNOME servers, saving to USB sticks formatted FAT or exFAT, and very large copies.

Tried it? Tell us what worked in an [issue](https://github.com/smodugno/MyTerm/issues).
