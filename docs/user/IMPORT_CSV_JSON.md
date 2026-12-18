# Importing sessions from a CSV or JSON list

Session > Import > **CSV or JSON list…** reads a server list (a spreadsheet, a CMDB export) into saved sessions
(SESS-007). Before anything is saved, MyXterm shows what it would add and lists every row it can't use, with its line
(CSV) or entry number (JSON) and the reason. Nothing is written until you press Import. Importing the same file again
adds nothing new.

Passwords are never imported. A `password` column is counted and reported, never read into a session: add passwords
as credentials afterwards.

## The file

- Text in **UTF-8** (in Excel: *Save as* › *CSV UTF-8*). Other encodings are refused. At most 16 MiB.
- **CSV**: the first line names the columns, in any order; case, spaces, `-` and `.` in the names don't matter. The
  separator is comma, semicolon or tab, whichever the first line uses. Values in double quotes may hold the separator,
  line breaks and `""` for a quote. At most 64 columns and 100,000 rows.
- **JSON**: a list of objects, or an object whose `"sessions"` key holds that list. Keys are the column names below;
  values are text or numbers (`null` = not set).

## Columns

| Column | Other names | Value |
|---|---|---|
| `host` (required) | `hostname`, `host name`, `address`, `ip`, `ip address`, `server` | Host name or address. No spaces, `@` or `,`; never starting with `-`. |
| `name` | `session`, `session name`, `label`, `title` | Name in the session tree. Default: the host. |
| `type` | `kind`, `protocol`, `session type` | `ssh` (default), `telnet`, `mosh`, `rdp` or `vnc`. |
| `port` | | 1–65535. Default: the type's own port. |
| `user` | `username`, `user name`, `login` | SSH, Mosh and RDP. Ignored (and reported) for Telnet and VNC. |
| `folder` | `path`, `group`, `directory` | Folder path with `/` or `\` between levels, e.g. `DC-East/Firewalls`. At most 32 levels of 64 characters. |
| `environment` | `env` | `prod`, `staging`, `lab` or your own label: letters, digits, spaces, `-` `_` `.`, at most 12 characters. |
| `notes` | `note`, `comment`, `comments`, `description` | Free text; line breaks are kept. |
| `jump` | `jump host`, `jumphost`, `proxyjump`, `proxy jump`, `gateway` | SSH only: jump hosts in order, as OpenSSH's ProxyJump (`user@bastion:22, user@inner`). |
| `identity_file` | `identityfile`, `key`, `private key`, `key file` | SSH and Mosh: path of the private key file. |
| `password` | `pass`, `passwd`, `secret` | Never imported; only counted. |

Any other column is reported as not used. A value longer than 4096 bytes makes its row invalid.

## Examples

```csv
name;host;port;user;folder;type;environment
core-sw;192.0.2.1;22;ops;DC-East/Core;ssh;prod
lab-rdp;192.0.2.20;;admin;Lab;rdp;lab
```

```json
[
  {"name": "core-sw", "host": "192.0.2.1", "port": 22, "user": "ops", "folder": "DC-East/Core", "environment": "prod"},
  {"name": "lab-rdp", "host": "192.0.2.20", "type": "rdp", "user": "admin", "folder": "Lab"}
]
```
