# Links (OSC 8) and prompt marks (OSC 133)

## Links

Programs can print text that links somewhere else (OSC 8): `ls --hyperlink=auto`, `gcc` diagnostics, `systemctl`,
`git`, `delta` and others. MyTerm shows such text normally; when you point at it, it is underlined and a plate at the
bottom of the pane shows **the address it really goes to**, with the host in bold. The text on screen is chosen by the
program and can say anything; the plate is what counts.

Nothing opens on its own. ⌘-click (macOS) or Ctrl-click (Windows, Linux) a link, or use **Links on screen…** in the
palette (Tab moves between links, Enter activates, C copies the address, Esc ends). What happens depends on the kind of
address:

| Address | What ⌘/Ctrl-click does |
|---|---|
| `https://` / `http://` with a normal host | opens in your browser |
| … whose text names a different host, or whose address hides the host (`good.com@evil.example`, `%`-escaped host) | a card shows the full address; Enter opens |
| `mailto:` `ssh:` `sftp:` `ftp:` `tel:` `telnet:` `rdp:` `vnc:` | a card shows the full address; Enter opens it with your system's app |
| `file://` from a local shell, for a file on this computer | a card; Enter **shows** the file in Finder / the file manager (never opens or runs it) |
| `file://` from a remote session, or naming another machine | never opens (Copy only) |
| `javascript:` `data:` `vbscript:` `ms-…:` `smb:` `shell:` `search-ms:` and similar | never opens (Copy only) |
| anything else | a card with **Copy** first; O opens it with your system's handler; Enter does nothing |

Limits: an address longer than 2083 characters, with spaces or non-ASCII characters, or without a proper scheme is not
treated as a link (the text still shows). A session keeps at most 4096 link addresses (1 MB); the oldest are forgotten
first and their text stops being a link.

Plain output without OSC 8 is scanned too: `http://` and `https://` addresses, absolute file paths (`/var/log/syslog`, `C:\Users\you\notes.txt`) and IPv4/IPv6 addresses, also when they wrap onto the next row. Pointing at one underlines it and shows the full target at the bottom of the pane. ⌘/Ctrl-click opens a card with the full target first: Enter opens a web address in your browser; a local file path is shown in the file manager (never opened or run); a path printed by a remote session is never opened on your computer; an IP address is shown with Copy first and never opened by the click. A plain click never opens anything.

## Prompt marks

If your shell marks its prompts (OSC 133), MyTerm can:

- jump to the previous / next prompt: **⌘↑ / ⌘↓** (macOS), **Ctrl+Shift+PgUp / PgDn** (Windows, Linux), also in the
  palette;
- show a small red square in the left margin next to the prompt of a command that failed (exit code not 0);
- copy the output of the last command: **Copy last command output** in the palette.

The terminal stays a normal terminal: there are no command blocks, and copying, searching and logging are the same
with or without marks. Marks are hints from the shell: a program can print fake ones, so they only move the view and
colour the margin, never run anything.

Not available yet in local shells on Windows.

### fish

Recent fish versions (4.0 and later) send these marks themselves.

### bash (`~/.bashrc`)

```bash
__MyTerm_d() { printf '\033]133;D;%s\007' "$?"; }
PROMPT_COMMAND="__MyTerm_d${PROMPT_COMMAND:+;$PROMPT_COMMAND}"
PS1='\[\033]133;A\007\]'"$PS1"'\[\033]133;B\007\]'
PS0='\033]133;C\007'
```

`__MyTerm_d` must come first in `PROMPT_COMMAND` so it sees the command's exit code. `PS0` needs bash 4.4 or later.

### zsh (`~/.zshrc`)

```zsh
__MyTerm_d() { print -n "\e]133;D;$?\a" }
__MyTerm_c() { print -n "\e]133;C\a" }
precmd_functions=(__MyTerm_d $precmd_functions)
autoload -Uz add-zsh-hook
add-zsh-hook preexec __MyTerm_c
PS1=$'%{\e]133;A\a%}'"$PS1"$'%{\e]133;B\a%}'
```

Put these lines after any prompt theme so the theme doesn't replace `PS1` afterwards.

## If something looks wrong

`MyTerm_PTY_PARSER=alacritty` (environment variable, set before starting MyTerm) switches local shells on macOS and
Linux back to the previous parser for this release: links are then not filtered and prompt marks are not recorded.
