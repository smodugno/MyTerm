//! Saved sessions and OpenSSH config import.
//!
//! v0.2 storage is a single TOML file in the platform's app-data directory (written atomically). It holds no secrets:
//! passwords and keys stay in the OS keychain / ssh-agent / key files (ENGINEERING_RULES §5). The SQLite store and linked TOML
//! folders of UI_SPEC §7 replace this file in M07 without changing the `Entry` model.

#![forbid(unsafe_code)]

pub mod audit_log;
pub mod backup;
pub mod csv_json;
pub mod demo;
pub mod env_forward;
pub mod env_labels;
pub mod fields;
pub mod mobaxterm;
pub mod mremoteng;
pub mod putty;
pub mod reattach;
pub mod royal_ts;
pub mod securecrt;
pub mod smart_folders;
pub mod ssh_config;
pub mod variables;
pub mod workspaces;

pub mod linked;
pub mod login_steps;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use myterm_trash::{self as trash};

/// Where a session comes from; imported entries are read-only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    #[default]
    Saved,
    /// A session loaded from a linked TOML folder (SESS-003): the shared file is the truth, it is
    /// shown read-only and never written back by this machine.
    Linked,
    SshConfig,
}

/// Session type (the icon row of the session editor). Only types that really work are listed; new ones are
/// added together with their transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Ssh,
    /// Local shell on this machine (`host` unused).
    Local,
    /// Serial console (`serial` holds the port and line settings; `host` unused).
    Serial,
    /// Telnet (cleartext): `host`, and `port` (default 23).
    Telnet,
    /// Remote Desktop, opened in the system client (SESS-111): `host`, `user`, `port` (default 3389), `desktop`.
    Rdp,
    /// VNC, opened in the system viewer (SESS-111): `host`, `port` (default 5900), `desktop`.
    Vnc,
    /// Mosh through the external `mosh` client (PROTO-002): `host`, `user`, `port` (the SSH port, default 22).
    Mosh,
}

impl Kind {
    pub fn is_default(&self) -> bool {
        *self == Kind::Ssh
    }

    /// Display name ("SSH", "RDP" …).
    pub fn name(self) -> &'static str {
        match self {
            Kind::Ssh => "SSH",
            Kind::Local => "Local shell",
            Kind::Serial => "Serial",
            Kind::Telnet => "Telnet",
            Kind::Rdp => "RDP",
            Kind::Vnc => "VNC",
            Kind::Mosh => "Mosh",
        }
    }

    /// RDP or VNC: opened in an external client, never in a terminal tab.
    pub fn is_remote_desktop(self) -> bool {
        matches!(self, Kind::Rdp | Kind::Vnc)
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// Default telnet port.
pub const TELNET_PORT: u16 = 23;
/// Default Remote Desktop port.
pub const RDP_PORT: u16 = 3389;
/// Default VNC port (display :0).
pub const VNC_PORT: u16 = 5900;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Parity {
    #[default]
    None,
    Odd,
    Even,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Flow {
    #[default]
    None,
    /// Hardware flow control.
    RtsCts,
    /// Software flow control.
    XonXoff,
}

fn default_baud() -> u32 {
    9600
}
fn is_default_baud(b: &u32) -> bool {
    *b == 9600
}
fn default_data_bits() -> u8 {
    8
}
fn is_default_data_bits(b: &u8) -> bool {
    *b == 8
}
fn default_stop_bits() -> u8 {
    1
}
fn is_default_stop_bits(b: &u8) -> bool {
    *b == 1
}
fn is_default<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

/// Serial port and line settings (SER-001). Defaults are 9600 8N1 without flow control; only what differs is
/// written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SerialOptions {
    /// `/dev/cu.usbserial-1410`, `/dev/ttyUSB0`, `COM3`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub port: String,
    #[serde(default = "default_baud", skip_serializing_if = "is_default_baud")]
    pub baud: u32,
    #[serde(
        default = "default_data_bits",
        skip_serializing_if = "is_default_data_bits"
    )]
    pub data_bits: u8,
    #[serde(default, skip_serializing_if = "is_default")]
    pub parity: Parity,
    #[serde(
        default = "default_stop_bits",
        skip_serializing_if = "is_default_stop_bits"
    )]
    pub stop_bits: u8,
    #[serde(default, skip_serializing_if = "is_default")]
    pub flow: Flow,
    /// BREAK length in milliseconds; `None` = 250 ms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub break_ms: Option<u32>,
}

impl Default for SerialOptions {
    fn default() -> Self {
        SerialOptions {
            port: String::new(),
            baud: default_baud(),
            data_bits: default_data_bits(),
            parity: Parity::None,
            stop_bits: default_stop_bits(),
            flow: Flow::None,
            break_ms: None,
        }
    }
}

impl SerialOptions {
    pub fn is_default(&self) -> bool {
        *self == SerialOptions::default()
    }

    /// "9600 8N1", with the flow control when it isn't none: "115200 8N1 RTS/CTS".
    pub fn summary(&self) -> String {
        let p = match self.parity {
            Parity::None => 'N',
            Parity::Odd => 'O',
            Parity::Even => 'E',
        };
        let flow = match self.flow {
            Flow::None => "",
            Flow::RtsCts => " RTS/CTS",
            Flow::XonXoff => " XON/XOFF",
        };
        format!(
            "{} {}{p}{}{flow}",
            self.baud, self.data_bits, self.stop_bits
        )
    }
}

/// "Advanced SSH settings" of the session editor. Every option maps to one structured `ssh -o` argument;
/// nothing is passed through a shell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct SshOptions {
    #[serde(default, skip_serializing_if = "is_false")]
    pub compression: bool,
    /// X11 forwarding (SSH-018). Untrusted unless `x11_trusted` is set too: see [`SshOptions::x11_mode`].
    #[serde(default, skip_serializing_if = "is_false")]
    pub x11: bool,
    /// Trusted X11 forwarding: remote X clients get full access to the local display. Written only when set, so
    /// files with untrusted or no forwarding stay readable by earlier versions.
    #[serde(default, skip_serializing_if = "is_false")]
    pub x11_trusted: bool,
    /// Agent forwarding (`ForwardAgent`): off by default, shown with a warning in the editor.
    #[serde(default, skip_serializing_if = "is_false")]
    pub agent_forwarding: bool,
    /// `ServerAliveInterval` in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keepalive_secs: Option<u32>,
    /// Command run on the remote instead of the login shell (`RemoteCommand`), e.g. `sudo -i`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_command: Option<String>,
    /// SSH-107: a login step script (text understood by `login_steps::LoginSteps`) run after the connection is
    /// up: wait for a prompt, send text, or release the saved credential with one press. `None` = the login
    /// shell starts normally. The script is not a secret; only the vault secret is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_steps: Option<String>,
    /// `ConnectTimeout` in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connect_timeout_secs: Option<u32>,
    /// Which SSH implementation opens the terminal. Written only when it differs from this platform's default.
    #[serde(default, skip_serializing_if = "Engine::is_platform_default")]
    pub engine: Engine,
    /// ProxyCommand as an argv list (SSH-010): element 0 is the program (absolute path or bare name), each later
    /// element one argument; `%h %p %r %%` are filled in. Never a shell string. Exclusive with `proxy`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub proxy_command: Vec<String>,
    /// SOCKS5 / HTTP CONNECT proxy in front of the first hop (SSH-010).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy: Option<Proxy>,
    /// SSH-108: opt-in auto-reattach to a named remote tmux/screen session on connect and reconnect. Never used on
    /// a PROD session; exclusive with `remote_command`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reattach: Option<Box<reattach::Reattach>>,
    /// SSH-103: per-session locale (`LANG`, `LC_*`) and custom environment forwarding. Off and omitted by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_forward: Option<Box<env_forward::EnvForward>>,
}

/// Proxy protocol (SSH-010).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProxyKind {
    Socks5,
    Http,
}

/// A SOCKS5 or HTTP CONNECT proxy. The password, if any, is a named credential (OS keychain), never this file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proxy {
    pub kind: ProxyKind,
    pub host: String,
    pub port: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Id of a named credential whose secret is the proxy password (built-in engine). Its login name is used when
    /// `username` is empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential: Option<String>,
}

/// Proxy host names: letters, digits and `. - _ :` (IPv6 literals), not starting with `-`, at most 253 bytes. The
/// set is safe unquoted in any shell, which the system-OpenSSH engine relies on.
pub fn valid_proxy_host(h: &str) -> bool {
    !h.is_empty()
        && h.len() <= 253
        && !h.starts_with('-')
        && h.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':'))
}

impl Proxy {
    /// Host, port 1–65535, user name (printable, no spaces, ≤ 255 bytes, not an option, no `:` for HTTP Basic).
    pub fn validate(&self) -> Result<(), String> {
        if !valid_proxy_host(&self.host) {
            return Err(format!(
                "invalid proxy host `{}` (letters, digits and . - _ : only)",
                self.host
            ));
        }
        if self.port == 0 {
            return Err("proxy port must be 1–65535".into());
        }
        if let Some(u) = &self.username {
            let bad = u.is_empty()
                || u.len() > 255
                || u.starts_with('-')
                || u.chars().any(|c| c.is_control() || c.is_whitespace())
                || (self.kind == ProxyKind::Http && u.contains(':'));
            if bad {
                return Err(format!("invalid proxy user name `{u}`"));
            }
        }
        Ok(())
    }
}

/// ProxyCommand argv rules: 1–64 elements of at most 4096 bytes, no control characters, element 0 an absolute path
/// (`/x`, `C:\x`, `\\server\x`) or a bare program name and never an option, and only the `%h %p %r %%` tokens.
pub fn validate_proxy_command(argv: &[String]) -> Result<(), String> {
    let Some(program) = argv.first() else {
        return Err("the proxy command is empty".into());
    };
    if argv.len() > 64 {
        return Err("the proxy command has more than 64 arguments".into());
    }
    for a in argv {
        if a.len() > 4096 {
            return Err("a proxy command argument is too long".into());
        }
        if a.chars().any(char::is_control) {
            return Err("the proxy command can't contain control characters".into());
        }
        let mut it = a.chars();
        while let Some(c) = it.next() {
            if c == '%' && !matches!(it.next(), Some('h' | 'p' | 'r' | '%')) {
                return Err(format!(
                    "`{a}`: only %h, %p, %r and %% are allowed in the proxy command"
                ));
            }
        }
    }
    let b = program.as_bytes();
    let absolute = program.starts_with('/')
        || program.starts_with("\\\\")
        || (b.len() >= 3
            && b[0].is_ascii_alphabetic()
            && b[1] == b':'
            && matches!(b[2], b'\\' | b'/'));
    let bare = program
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'));
    if program.is_empty() || program.starts_with('-') || !(absolute || bare) {
        return Err(format!(
            "the proxy program must be an absolute path or a plain program name, not `{program}`"
        ));
    }
    Ok(())
}

/// The SSH implementation behind a session's terminal (ADR-0004).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Engine {
    /// The system OpenSSH client in a PTY (reads `~/.ssh/config`; ControlMaster shares the connection with Files).
    System,
    /// MyTerm's built-in engine (russh): in-pane sign-in cards and stored passwords.
    Builtin,
}

impl Engine {
    /// System OpenSSH on macOS and Linux; the built-in engine on Windows, whose OpenSSH has no ControlMaster.
    pub const fn platform_default() -> Engine {
        if cfg!(windows) {
            Engine::Builtin
        } else {
            Engine::System
        }
    }

    pub fn is_platform_default(&self) -> bool {
        *self == Engine::platform_default()
    }
}

impl Default for Engine {
    fn default() -> Engine {
        Engine::platform_default()
    }
}

/// X11 forwarding of a session, from [`SshOptions::x11`] and [`SshOptions::x11_trusted`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum X11Forward {
    Off,
    /// Remote clients are restricted by the X SECURITY extension (OpenSSH `ForwardX11Trusted no`). The default.
    Untrusted,
    Trusted,
}

impl SshOptions {
    pub fn is_default(&self) -> bool {
        *self == SshOptions::default()
    }

    /// The X11 forwarding mode both engines use. `x11_trusted` without `x11` is Off (X11_R1 S9).
    pub fn x11_mode(&self) -> X11Forward {
        match (self.x11, self.x11_trusted) {
            (false, _) => X11Forward::Off,
            (true, false) => X11Forward::Untrusted,
            (true, true) => X11Forward::Trusted,
        }
    }

    /// The parsed login step script, or the validation error for the stored text (SSH-107).
    pub fn login_steps(&self) -> Option<Result<login_steps::LoginSteps, String>> {
        self.login_steps
            .as_ref()
            .map(|text| login_steps::LoginSteps::parse(text))
    }

    pub fn set_x11_mode(&mut self, m: X11Forward) {
        self.x11 = m != X11Forward::Off;
        self.x11_trusted = m == X11Forward::Trusted;
    }

    /// The proxy settings, validated (SSH-010).
    pub fn validate_proxy(&self) -> Result<(), String> {
        if self.proxy.is_some() && !self.proxy_command.is_empty() {
            return Err("choose either a proxy or a proxy command, not both".into());
        }
        if let Some(p) = &self.proxy {
            p.validate()?;
        }
        if !self.proxy_command.is_empty() {
            validate_proxy_command(&self.proxy_command)?;
        }
        Ok(())
    }
}

/// RDP in a tab: whether Network Level Authentication is required (PROTO-003, RDP_TLS_GFX_R1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RdpNla {
    /// Offer NLA and TLS; the server picks (NLA whenever it can). TLS without NLA needs the user's consent per host.
    #[default]
    Prefer,
    /// Offer NLA only; a server without it is refused.
    Require,
}

fn is_prefer(n: &RdpNla) -> bool {
    *n == RdpNla::Prefer
}

/// RDP / VNC settings (SESS-111). The client asks for the password itself: MyTerm never writes one to a file or a
/// command line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(from = "DesktopOptionsFile")]
pub struct DesktopOptions {
    /// Id of a saved SSH session whose connection carries a local forward to `host:port`; the client then connects
    /// to `127.0.0.1:<local port>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tunnel_via: Option<String>,
    /// RDP: full screen instead of a window.
    #[serde(default, skip_serializing_if = "is_false")]
    pub fullscreen: bool,
    /// FreeRDP clients only: accept the server certificate on first use (`/cert:tofu`). Off unless ticked.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cert_tofu: bool,
    /// RDP (PROTO-003): `Some(true)` always opens in a MyTerm tab, `Some(false)` always in the system client,
    /// `None` follows the app setting "Open RDP sessions in a tab".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embed: Option<bool>,
    /// RDP in a tab: `nla = "require"` refuses servers without NLA; the default offers NLA and TLS. Replaces the
    /// old `tls_without_nla = true` (which meant what is now the default; read, never written).
    #[serde(default, skip_serializing_if = "is_prefer")]
    pub nla: RdpNla,
    /// RDP in a tab: don't use the graphics pipeline (MS-RDPEGFX), bitmap updates only.
    #[serde(default, skip_serializing_if = "is_false")]
    pub legacy_graphics: bool,
    /// VNC in a tab (PROTO-004): only connect with VeNCrypt X.509 TLS. Written only when ticked, so a file only
    /// becomes unreadable for an older build when the user really set it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub require_tls: bool,
    /// RDP in a tab (issue #288): every this many minutes without input, nudge the remote pointer one pixel and
    /// back, so the remote session doesn't lock or log off on its idle timeout. `None`: off (the default). Never
    /// a key. Written only when set. Values are clamped to [`KEEP_ALIVE_MINS`] when used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep_alive_mins: Option<u16>,
}

/// The keep-alive intervals the session editor offers, in minutes (issue #288). A hand-edited value is clamped to
/// the first and last.
pub const KEEP_ALIVE_MINS: [u16; 5] = [1, 4, 9, 14, 29];

impl DesktopOptions {
    /// The keep-alive interval in effect, in minutes, clamped to the offered range; `None`: off.
    pub fn keep_alive(&self) -> Option<u16> {
        self.keep_alive_mins.filter(|m| *m > 0).map(|m| {
            m.clamp(
                KEEP_ALIVE_MINS[0],
                KEEP_ALIVE_MINS[KEEP_ALIVE_MINS.len() - 1],
            )
        })
    }
}

/// What the file may hold: [`DesktopOptions`] plus keys only read for older files.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct DesktopOptionsFile {
    #[serde(default)]
    tunnel_via: Option<String>,
    #[serde(default)]
    fullscreen: bool,
    #[serde(default)]
    cert_tofu: bool,
    #[serde(default)]
    embed: Option<bool>,
    #[serde(default)]
    nla: Option<RdpNla>,
    #[serde(default)]
    legacy_graphics: bool,
    #[serde(default)]
    require_tls: bool,
    #[serde(default)]
    keep_alive_mins: Option<u16>,
    /// Before RDP_TLS_GFX: "allow TLS without NLA". It maps to `prefer`, which is the default now; an explicit `nla`
    /// beside it wins (both present: the stricter one, since `tls_without_nla` can only loosen).
    #[serde(default)]
    tls_without_nla: bool,
}

impl From<DesktopOptionsFile> for DesktopOptions {
    fn from(f: DesktopOptionsFile) -> DesktopOptions {
        let nla = match (f.nla, f.tls_without_nla) {
            (Some(n), _) => n,
            (None, true) => RdpNla::Prefer,
            (None, false) => RdpNla::default(),
        };
        DesktopOptions {
            tunnel_via: f.tunnel_via,
            fullscreen: f.fullscreen,
            cert_tofu: f.cert_tofu,
            embed: f.embed,
            nla,
            legacy_graphics: f.legacy_graphics,
            require_tls: f.require_tls,
            keep_alive_mins: f.keep_alive_mins,
        }
    }
}

impl DesktopOptions {
    pub fn is_default(&self) -> bool {
        *self == DesktopOptions::default()
    }
}

/// Whether a session logs by itself when it opens (TERM-014, per session). Unknown values fail the load like any
/// other unknown field, so an older build never silently stops logging a session marked "always"
/// (SESSION_LOGGING_R1 M5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LogMode {
    /// As Settings → Logging says.
    #[default]
    Follow,
    Always,
    /// Not started automatically (Pane → Start or stop logging still works, with this session's settings). A
    /// policy that forces logging for PROD wins over this.
    Never,
}

/// Per-session log format override.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogFormat {
    Plain,
    Raw,
}

/// Per-session timestamp override.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogStamps {
    Off,
    Local,
    Utc,
}

/// "If the log file exists". There is no overwrite (SESSION_LOGGING_R1 M4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LogIfExists {
    #[default]
    New,
    Append,
}

/// A session's own logging settings, the `[session.log]` table. Every field left out follows Settings → Logging, so
/// files from before this table load as "follow app settings".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct LogOptions {
    #[serde(default, skip_serializing_if = "is_default")]
    pub mode: LogMode,
    /// Log folder. Relative = inside the app's log folder (the normal form, portable between machines); a full path
    /// or `~/…` only as typed in this machine's editor (imports drop it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    /// File name template (`myterm_sessionlog::expand`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub if_exists: Option<LogIfExists>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<LogFormat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timestamps: Option<LogStamps>,
}

impl LogOptions {
    pub fn is_default(&self) -> bool {
        *self == LogOptions::default()
    }

    /// Whether `folder` is a full path (or `~/…`) rather than a folder inside the app's log folder.
    pub fn folder_is_absolute(&self) -> bool {
        self.folder.as_deref().is_some_and(|f| {
            let f = f.trim();
            f.starts_with('~')
                || f.starts_with('/')
                || f.starts_with('\\')
                || std::path::Path::new(f).is_absolute()
                || f.as_bytes().get(1) == Some(&b':')
        })
    }

    /// What an imported entry may keep (SESSION_LOGGING_R1 M1.3): a session file from elsewhere chooses no folder
    /// outside the app's log folder and never appends to an existing file. Returns whether anything was dropped.
    pub fn neutralise_for_import(&mut self) -> bool {
        let mut changed = false;
        if self.folder_is_absolute() {
            self.folder = None;
            changed = true;
        }
        if self.if_exists == Some(LogIfExists::Append) {
            self.if_exists = None;
            changed = true;
        }
        changed
    }
}

/// How a session sends a paste (TERM-104, MobaXterm's "Paste delay"): all at once, or line by line or in chunks with
/// a pause between them, for serial consoles and network gear that lose input arriving faster than they read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PastePacing {
    #[default]
    Off,
    Lines,
    Chunks,
    /// Line by line, each after the previous line's echo (any output) arrived.
    Echo,
}

/// Pause between lines or chunks when the session doesn't set one, in ms.
pub const PASTE_DELAY_MS: u32 = 50;
/// Chunk size when the session doesn't set one, in bytes.
pub const PASTE_CHUNK_BYTES: u32 = 64;
/// The longest pause between lines or chunks, in ms.
pub const PASTE_DELAY_MAX_MS: u32 = 10_000;
/// The smallest and largest chunk, in bytes.
pub const PASTE_CHUNK_MIN: u32 = 4;
pub const PASTE_CHUNK_MAX: u32 = 4096;
/// How long a line waits for its echo when the session doesn't set it, in ms; no echo by then stops the paste.
pub const PASTE_ECHO_TIMEOUT_MS: u32 = 2000;
/// The longest wait for an echo, in ms.
pub const PASTE_ECHO_TIMEOUT_MAX_MS: u32 = 30_000;

/// A session's paste pacing, the `[session.paste]` table (TERM-104). Left out = pastes go at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PasteOptions {
    #[serde(default, skip_serializing_if = "is_default")]
    pub pacing: PastePacing,
    /// Pause between lines or chunks in ms; `None` = [`PASTE_DELAY_MS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delay_ms: Option<u32>,
    /// Chunks: bytes per chunk; `None` = [`PASTE_CHUNK_BYTES`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chunk_bytes: Option<u32>,
    /// Echo: how long a line waits for its echo in ms; `None` = [`PASTE_ECHO_TIMEOUT_MS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub echo_timeout_ms: Option<u32>,
}

impl PasteOptions {
    pub fn is_default(&self) -> bool {
        *self == PasteOptions::default()
    }

    /// The pacing in effect: `None` when pastes go at once, else the pacing, the pause in ms and the chunk size,
    /// held to their limits (a hand-edited file can't make a paste wait for hours, nor go a byte at a time).
    pub fn effective(&self) -> Option<(PastePacing, u32, u32)> {
        if self.pacing == PastePacing::Off {
            return None;
        }
        let delay = self
            .delay_ms
            .unwrap_or(PASTE_DELAY_MS)
            .min(PASTE_DELAY_MAX_MS);
        let chunk = self
            .chunk_bytes
            .unwrap_or(PASTE_CHUNK_BYTES)
            .clamp(PASTE_CHUNK_MIN, PASTE_CHUNK_MAX);
        Some((self.pacing, delay, chunk))
    }

    /// The wait for an echo in effect, in ms, held to 1–[`PASTE_ECHO_TIMEOUT_MAX_MS`].
    pub fn echo_timeout(&self) -> u32 {
        self.echo_timeout_ms
            .unwrap_or(PASTE_ECHO_TIMEOUT_MS)
            .clamp(1, PASTE_ECHO_TIMEOUT_MAX_MS)
    }
}

/// Per-host legacy algorithm opt-in (SSH-015). All fields default to `false`; serialized only when at least one is `true`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct LegacyOptions {
    #[serde(default, skip_serializing_if = "is_false")]
    pub rsa_sha1_user_sig: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub ssh_rsa_host_key: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub kex_dh_group1_sha1: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub kex_dh_group14_sha1: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub cbc_ciphers: bool,
    /// Allow SHA-1 `hmac-sha1` / `hmac-sha1-etm@openssh.com` MACs (SSH-015).
    #[serde(default, skip_serializing_if = "is_false")]
    pub hmac_sha1: bool,
}

impl LegacyOptions {
    pub fn is_all_false(&self) -> bool {
        !self.rsa_sha1_user_sig
            && !self.ssh_rsa_host_key
            && !self.kex_dh_group1_sha1
            && !self.kex_dh_group14_sha1
            && !self.cbc_ciphers
            && !self.hmac_sha1
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
/// How a session's tab title follows the remote program's OSC 0/2 (TERM-110).
pub enum TitlePolicy {
    /// Keep the session/manual name; OSC 0/2 does not change the tab title (the pre-TERM-110 behaviour).
    #[default]
    SessionName,
    /// Follow the latest OSC title; the session name/identity is the fallback while it is empty.
    OscTitle,
    /// Freeze the title at lock time; OSC 0/2 does not change it until unlocked.
    Locked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// Stable id (kept across renames and moves).
    pub id: String,
    pub name: String,
    /// Folder path, e.g. ["DC-East", "Firewalls"]; empty = top level.
    #[serde(default)]
    pub folder: Vec<String>,
    pub host: String,
    #[serde(default)]
    pub user: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
    /// ProxyJump chain, comma-separated like OpenSSH.
    #[serde(default)]
    pub jump: Option<String>,
    #[serde(default)]
    pub identity_file: Option<String>,
    /// prod | staging | lab | custom tag (≤ 5 chars), UI_SPEC §5.
    #[serde(default)]
    pub environment: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Kind::is_default")]
    pub kind: Kind,
    /// Id of a named credential (username + secret held in the OS keychain), shared by many sessions.
    /// The secret itself is never in this file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential: Option<String>,
    #[serde(default, skip_serializing_if = "SshOptions::is_default")]
    pub ssh: SshOptions,
    /// Serial sessions: port and line settings.
    #[serde(default, skip_serializing_if = "SerialOptions::is_default")]
    pub serial: SerialOptions,
    /// Local shell sessions: start directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub working_dir: Option<String>,
    /// Local shell sessions: absolute path of the shell (TERM-111); `None` = the platform default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shell: Option<String>,
    /// Local shell sessions on Windows: a WSL distribution, opened as `wsl.exe -d <name>`; wins over `shell`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wsl_distro: Option<String>,
    /// RDP / VNC sessions.
    #[serde(default, skip_serializing_if = "DesktopOptions::is_default")]
    pub desktop: DesktopOptions,
    #[serde(default, skip_serializing_if = "is_false")]
    pub favorite: bool,
    /// "Prevent close" (TERM-105): closing the session's tab, pane or the app is refused with an explanation
    /// until this flag is cleared in the session editor.
    #[serde(default, skip_serializing_if = "is_false")]
    pub prevent_close: bool,
    /// "SCP only" (SSH-107): Files on this session never open SFTP and use single-file SCP transfers instead.
    /// Off by default; serialized only when true.
    #[serde(default, skip_serializing_if = "is_false")]
    pub scp_only: bool,
    /// Per-host opt-in for legacy/deprecated SSH algorithms (SSH-015). All false by default; serialized only
    /// when at least one is true. Legacy algorithms are never enabled implicitly and their use is reported.
    #[serde(default, skip_serializing_if = "LegacyOptions::is_all_false")]
    pub legacy: LegacyOptions,
    /// Terminal sessions: this session's logging (TERM-014). Default = follow Settings → Logging.
    #[serde(default, skip_serializing_if = "LogOptions::is_default")]
    pub log: LogOptions,
    /// Terminal sessions: how a paste is sent (TERM-104). Default = all at once.
    #[serde(default, skip_serializing_if = "PasteOptions::is_default")]
    pub paste: PasteOptions,
    /// Terminal sessions (SSH, Mosh, Telnet, local shells outside Windows): the terminal type told to the server, as
    /// `TERM` or the SSH pty-req / telnet TTYPE answer (TERM-126). `None` = [`DEFAULT_TERM`]. Only the name sent
    /// changes; MyTerm always emulates xterm. Checked by [`valid_term`]; written only when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub term: Option<String>,
    /// How the tab title follows OSC 0/2 (TERM-110). Default `SessionName`: the session/manual name wins and OSC
    /// titles are ignored; `OscTitle` follows the latest title, `Locked` freezes it.
    #[serde(default)]
    pub title_policy: TitlePolicy,
    /// Terminal sessions: whether keyword highlighting of output is on (TERM-015). `None`: follow the app setting.
    #[serde(default, skip_serializing_if = "HighlightOptions::is_default")]
    pub highlight: HighlightOptions,
    /// Terminal emulation settings (TERM-016): how Backspace and Delete are encoded, keypad mode, answerback and
    /// charset. `None` = the app defaults.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub term_settings: Option<TermSettings>,
    /// Place inside its folder when the user arranged that folder by hand (issue #228): sessions with a place come
    /// first in that order, the rest follow by name. Absent = by name. Cleared when the session leaves the folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<u32>,
    /// SESS-116: custom fields of this session (plain key/value text, never secrets); a folder can add inherited
    /// fields (see `fields::effective_fields`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, String>,
    #[serde(skip)]
    pub origin: Origin,
}

/// The terminal type sent when a session sets none.
pub const DEFAULT_TERM: &str = "xterm-256color";

/// The terminal types offered as choices in the session editor (anything else is typed in "Other…"). `linux` is
/// left out on purpose: MyTerm sends xterm key sequences, so `TERM=linux` would break function keys and Home/End.
pub const TERM_CHOICES: [&str; 4] = [DEFAULT_TERM, "xterm", "vt220", "vt100"];

/// A terminal type a session may send: 1–64 characters from `A–Z a–z 0–9 . _ + -`, starting with a letter or digit.
/// The set is safe as an environment value, a pty-req string and a telnet TTYPE answer, and never reads as an option
/// (no leading `-`). Case is kept (some network gear wants `VT100`).
pub fn valid_term(t: &str) -> bool {
    let b = t.as_bytes();
    (1..=64).contains(&b.len())
        && b[0].is_ascii_alphanumeric()
        && b.iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'+' | b'-'))
}

/// Terminal sessions: whether keyword highlighting of output is on (TERM-015).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct HighlightOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

impl HighlightOptions {
    pub fn is_default(&self) -> bool {
        self.enabled.is_none()
    }
}

/// Whether `entry` highlights keyword output: its own flag when set, else the app setting `app`.
pub fn highlight_enabled(entry: Option<&Entry>, app: bool) -> bool {
    entry.and_then(|e| e.highlight.enabled).unwrap_or(app)
}

/// The highlight settings that apply to `entry` (TERM-015): its own on/off (else the app setting) and the rules
/// file of its folder (when it has one). Nothing is mutated and a folder is only read.
pub struct HighlightResolution {
    pub enabled: bool,
    /// The folder's rules file: absolute, or relative to the app config folder. `None` = built-ins plus the
    /// app-level custom file (if any).
    pub rules: Option<String>,
}

/// Resolve a session's highlight settings through its folder record.
pub fn resolve_highlight(
    entry: Option<&Entry>,
    folder: Option<&FolderRecord>,
    app_enabled: bool,
) -> HighlightResolution {
    HighlightResolution {
        enabled: entry
            .and_then(|e| e.highlight.enabled)
            .unwrap_or(app_enabled),
        rules: folder.and_then(|f| f.highlight_rules.clone()),
    }
}

impl Store {
    /// The folder record for a session's folder: the exact one, or the nearest explicit ancestor. `None` when the
    /// folder (or none of its parents) was given an explicit record.
    pub fn folder_record(&self, folder: &[String]) -> Option<&FolderRecord> {
        self.folder_records
            .iter()
            .filter(|r| folder.starts_with(&r.path))
            .max_by_key(|r| r.path.len())
    }

    /// The highlight settings that apply to `entry` in this store: the session's flag (else the app setting) and
    /// the folder's rules file.
    pub fn highlight_for(&self, entry: &Entry, app_enabled: bool) -> HighlightResolution {
        let folder = self.folder_record(&entry.folder);
        resolve_highlight(Some(entry), folder, app_enabled)
    }

    /// SESS-116: the custom fields of `entry` with the fields inherited from its folders merged in.
    pub fn effective_fields(&self, entry: &Entry) -> BTreeMap<String, String> {
        fields::effective_fields(entry, &self.folder_records)
    }

    /// SESS-116: a copy of `entry` whose `fields` are the effective fields (own plus inherited); used when connecting
    /// so `${field:NAME}` sees the inherited values. The store is never changed.
    pub fn entry_with_fields(&self, entry: &Entry) -> Entry {
        let merged = self.effective_fields(entry);
        if merged == entry.fields {
            return entry.clone();
        }
        let mut out = entry.clone();
        out.fields = merged;
        out
    }
}

impl Entry {
    /// The terminal type to send for this session: its own (checked with [`valid_term`]) or [`DEFAULT_TERM`]. A
    /// hand-edited value that isn't valid is refused here, so it never reaches a server or an environment.
    pub fn term_type(&self) -> Result<&str, String> {
        match self.term.as_deref() {
            None => Ok(DEFAULT_TERM),
            Some(t) if valid_term(t) => Ok(t),
            Some(t) => Err(format!(
                "terminal type `{}` isn't valid: letters, digits and . _ + - only, up to 64, starting with a letter or digit",
                t.escape_debug()
            )),
        }
    }
}

/// How Backspace is encoded (TERM-016): DEL (0x7F, the xterm default) or BS (0x08). The session setting chooses;
/// the app setting can be the default when a session doesn't choose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BackspaceMode {
    /// DEL (0x7F).
    #[default]
    Del,
    /// BS (0x08).
    Bs,
}

impl BackspaceMode {
    pub fn is_default(&self) -> bool {
        matches!(self, BackspaceMode::Del)
    }
    /// The byte this mode sends for a Backspace key.
    pub fn byte(self) -> u8 {
        match self {
            BackspaceMode::Del => 0x7f,
            BackspaceMode::Bs => 0x08,
        }
    }
}

/// How Delete is encoded (TERM-016): `ESC [ 3 ~` (the xterm default) or DEL (0x7F).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DeleteMode {
    /// `ESC [ 3 ~`.
    #[default]
    CsiTilde,
    /// DEL (0x7F).
    Del,
}

impl DeleteMode {
    pub fn is_default(&self) -> bool {
        matches!(self, DeleteMode::CsiTilde)
    }
}

/// Keypad / cursor-key mode (TERM-016): numeric sends CSI sequences (`ESC [ A`), application sends SS3 (`ESC O A`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum KeypadMode {
    #[default]
    Numeric,
    Application,
}

impl KeypadMode {
    pub fn is_default(&self) -> bool {
        matches!(self, KeypadMode::Numeric)
    }
}

/// Character set used to render incoming bytes (TERM-016). `Iso8859_1` is the default; the others map the 0x80-0xFF
/// bytes the same way cp1252/cp437 do where they agree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Charset {
    #[default]
    Iso8859_1,
    Cp437,
    Cp1252,
}

impl Charset {
    pub fn is_default(&self) -> bool {
        matches!(self, Charset::Iso8859_1)
    }
}

/// Terminal emulation settings saved per session (TERM-016). `None` in `Entry::term_settings` means "use the app
/// defaults"; the non-default fields of the struct are left out of the TOML so a default session stays minimal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TermSettings {
    #[serde(default, skip_serializing_if = "BackspaceMode::is_default")]
    pub backspace_mode: BackspaceMode,
    #[serde(default, skip_serializing_if = "DeleteMode::is_default")]
    pub delete_mode: DeleteMode,
    #[serde(default, skip_serializing_if = "KeypadMode::is_default")]
    pub keypad_mode: KeypadMode,
    /// What is sent on ENQ (0x05) when answerback is set; `None` = no answerback.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answerback: Option<String>,
    #[serde(default, skip_serializing_if = "Charset::is_default")]
    pub charset: Charset,
}

impl TermSettings {
    pub fn is_default(&self) -> bool {
        self.backspace_mode.is_default()
            && self.delete_mode.is_default()
            && self.keypad_mode.is_default()
            && self.answerback.is_none()
            && self.charset.is_default()
    }
}

/// The terminal emulation settings that apply to `entry`: its own when set, else the app defaults.
pub fn term_settings_for(entry: Option<&Entry>, app: TermSettings) -> TermSettings {
    entry
        .and_then(|e| e.term_settings.as_ref())
        .cloned()
        .unwrap_or(app)
}

/// The words that mean production on their own, whatever the labels say: `prod`, `production`, `prd` and `live`.
pub const PROD_ALIASES: [&str; 4] = ["prod", "production", "prd", "live"];

/// Whether `env` is one of the [`PROD_ALIASES`] (any case, surrounding spaces ignored). A custom environment typed in
/// the session editor that is one of them is PROD, never a label of its own (SESS-002).
pub fn is_prod_alias(env: &str) -> bool {
    let e = env.trim();
    PROD_ALIASES.iter().any(|a| e.eq_ignore_ascii_case(a))
}

/// Whether an environment tag means production: one of the [`PROD_ALIASES`], any case, surrounding spaces ignored, or
/// a custom label marked production-like ([`env_labels`], installed by the app). The one PROD test for every gate
/// (open-all, reconnect, restore, close sheets, paste guard) and every plate, so what the user sees and what the app
/// enforces can never disagree (WORKSPACES_R1 M1).
pub fn is_prod_env(env: &str) -> bool {
    is_prod_alias(env) || env_labels::installed_production_like(env.trim())
}

/// [`is_prod_env`] for an optional tag (`None` = unclassified, never PROD).
pub fn is_prod_tag(env: Option<&str>) -> bool {
    env.is_some_and(is_prod_env)
}

impl Entry {
    /// The session is production (see [`is_prod_env`]).
    pub fn is_prod(&self) -> bool {
        is_prod_tag(self.environment.as_deref())
    }

    /// `user@host:port` for display; "COM3 · 9600 8N1" for serial, "telnet host:23" for telnet.
    pub fn label(&self) -> String {
        match self.kind {
            Kind::Local => {
                let shell = match (&self.wsl_distro, &self.shell) {
                    (Some(d), _) => Some(format!("WSL {d}")),
                    (None, Some(s)) => Some(
                        s.rsplit(['/', '\\'])
                            .next()
                            .unwrap_or(s)
                            .trim_end_matches(".exe")
                            .to_string(),
                    ),
                    (None, None) => None,
                };
                return match (shell, &self.working_dir) {
                    (Some(s), Some(d)) => format!("{s} · {d}"),
                    (Some(s), None) => s,
                    (None, Some(d)) => format!("local · {d}"),
                    (None, None) => "local shell".into(),
                };
            }
            Kind::Rdp | Kind::Vnc => {
                let (scheme, default) = if self.kind == Kind::Rdp {
                    ("rdp", RDP_PORT)
                } else {
                    ("vnc", VNC_PORT)
                };
                let user = match (&self.user, self.kind) {
                    (Some(u), Kind::Rdp) => format!("{u}@"),
                    _ => String::new(),
                };
                let via = if self.desktop.tunnel_via.is_some() {
                    " · via SSH"
                } else {
                    ""
                };
                return format!(
                    "{scheme} {user}{}:{}{via}",
                    self.host,
                    self.port.unwrap_or(default)
                );
            }
            Kind::Serial => {
                let port = if self.serial.port.is_empty() {
                    "(no port)"
                } else {
                    &self.serial.port
                };
                return format!("{port} · {}", self.serial.summary());
            }
            Kind::Telnet => {
                return format!("telnet {}:{}", self.host, self.port.unwrap_or(TELNET_PORT));
            }
            Kind::Ssh | Kind::Mosh => {}
        }
        let mut s = String::new();
        if self.kind == Kind::Mosh {
            s.push_str("mosh ");
        }
        if let Some(u) = &self.user {
            s.push_str(u);
            s.push('@');
        }
        s.push_str(&self.host);
        if let Some(p) = self.port.filter(|p| *p != 22) {
            s.push_str(&format!(":{p}"));
        }
        s
    }

    /// Case-insensitive match against name, host, user, folder and environment (the sidebar filter).
    pub fn matches(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        search_text_matches(&self.search_text(), &q)
    }

    /// The lower-cased text [`Entry::matches`] searches. A list that filters many entries per keystroke keeps
    /// this per entry and calls [`search_text_matches`], instead of building it again for every entry.
    pub fn search_text(&self) -> String {
        let mut s = format!(
            "{} {} {} {} {} {}",
            self.name,
            self.host,
            self.serial.port,
            self.user.as_deref().unwrap_or(""),
            self.folder.join("/"),
            self.environment.as_deref().unwrap_or("")
        );
        // SESS-116: custom fields are searchable by key and value.
        for (k, v) in &self.fields {
            s.push(' ');
            s.push_str(k);
            s.push(' ');
            s.push_str(v);
        }
        s.to_lowercase()
    }
}

/// Whether every word of `query` occurs in `search_text` (from [`Entry::search_text`]). `query` is already
/// trimmed and lower-cased; an empty one matches everything.
pub fn search_text_matches(search_text: &str, query: &str) -> bool {
    query.split_whitespace().all(|w| search_text.contains(w))
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    version: u32,
    /// Explicit folders (empty ones included); every folder implied by a session path exists as well
    /// (SESSION_TREE_R1 §1.1). Absent in version-1 files.
    #[serde(default, rename = "folder", skip_serializing_if = "Vec::is_empty")]
    folders: Vec<FolderRecord>,
    #[serde(default, rename = "session")]
    sessions: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FolderRecord {
    pub path: Vec<String>,
    /// TERM-015: a rules file for sessions in this folder (absolute, or relative to the app config folder);
    /// `None` inherits the session/app setting. Absent in older files, so they keep reading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highlight_rules: Option<String>,
    /// SESS-116: custom fields inherited by every session under this folder (nearer folders and the session win).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, String>,
}

/// The persisted state of the store: sessions, their explicit folders and those folders' highlight rules.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct State {
    entries: Vec<Entry>,
    folders: Vec<Vec<String>>,
    folder_records: Vec<FolderRecord>,
}

/// The newest file format this build writes. A file with a higher version opens read-only.
pub const FILE_VERSION: u32 = 2;

/// What [`Store::import_counting`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Imported {
    pub added: usize,
    pub duplicates: usize,
    /// Entries whose log folder (outside the app's log folder) or "append" was dropped.
    pub log_reset: usize,
}

/// What an import would do ([`Store::import_preview`]): the counts [`Store::import_counting`] would report and the
/// folders the new sessions go in.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImportPreview {
    pub counts: Imported,
    pub folders: Vec<Vec<String>>,
}

/// The saved-session store.
#[derive(Debug)]
pub struct Store {
    path: PathBuf,
    entries: Vec<Entry>,
    /// Explicit folder paths (sorted, unique); see [`Store::folders`] for the union with implied ones.
    folders: Vec<Vec<String>>,
    /// The explicit folders' records (path plus their optional highlight rules), in file order.
    folder_records: Vec<FolderRecord>,
    /// The file was written by a newer MyTerm: shown, never overwritten.
    read_only: bool,
    /// Every change is refused with this reason (a portable data folder on read-only media, APP-101).
    locked: Option<String>,
    /// Changes on every mutation (process-wide unique), so views can cache what they derive from the store.
    revision: u64,
    /// The file as this store last read or wrote it (F-SEC-1): a save first checks that nobody changed it since.
    disk: myterm_paths::store::Fingerprint,
    /// The sessions, folders and folder rules as last read or written: the common base when another MyTerm changed
    /// the file meanwhile and the two are merged.
    base: State,
    /// After a refused save ([`Error::Conflict`]): the file as it is now, taken over once the refused change is
    /// rolled back, so the next attempt starts from the other window's version instead of clashing again.
    on_disk: Option<(State, myterm_paths::store::Fingerprint)>,
    /// Inline secrets found when the file was loaded or stripped during an edit: never written back, never stored.
    secret_findings: Vec<linked::SecretFinding>,
}

/// A process-wide unique revision: a reloaded store never reuses the number of the one it replaces.
fn next_revision() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static REVISION: AtomicU64 = AtomicU64::new(1);
    REVISION.fetch_add(1, Ordering::Relaxed)
}

/// One undoable change to the store. Every operation writes the file once (SESSION_TREE_R1 §1.6, F5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    /// A new, possibly empty, folder. Its parent must exist (or be the root).
    CreateFolder(Vec<String>),
    /// Rename the last component of a folder; refused if a sibling already has that name.
    RenameFolder { path: Vec<String>, name: String },
    /// Move sessions into a folder (root = empty path).
    Move {
        ids: Vec<String>,
        folder: Vec<String>,
    },
    /// Move a folder (with everything inside) under `parent`; refused into itself or its own descendants.
    MoveFolder {
        path: Vec<String>,
        parent: Vec<String>,
    },
    /// Remove the folder only: its sessions and sub-folders move up one level.
    Ungroup(Vec<String>),
    /// Delete the folder, its sub-folders and every session inside.
    DeleteFolder(Vec<String>),
    /// Delete sessions by id (the tree's Delete key; undoable like every operation here).
    DeleteSessions(Vec<String>),
    /// Rename one session (the tree's F2), undoable like the rest (RC1 S12.02). The name is trimmed; empty is refused.
    RenameSession { id: String, name: String },
    /// Arrange a folder by hand (issue #228): `ids` is the folder's order as shown. Listed sessions that are
    /// elsewhere move into it; each listed session takes its place; any other session in the folder (one another
    /// window added meanwhile) loses its place and follows by name.
    Arrange {
        folder: Vec<String>,
        ids: Vec<String>,
    },
    /// Back to name order in one folder (issue #228): every session in it loses its place.
    SortByName(Vec<String>),
    /// Set a folder's highlight rules file (`None` clears the folder's own spec, back to inheriting the session's).
    SetFolderRules {
        path: Vec<String>,
        rules: Option<String>,
    },
    /// Several operations as one: one write and one undo (a multi-selection move). If any part is refused,
    /// nothing changes.
    Batch(Vec<Op>),
}

/// The state before an operation; [`Store::undo`] restores it exactly.
#[derive(Debug, Clone)]
pub struct Undo {
    entries: Vec<Entry>,
    folders: Vec<Vec<String>>,
    folder_records: Vec<FolderRecord>,
    /// The state right after the operation: undoing reverts only what the operation changed, so changes another
    /// MyTerm made meanwhile (merged on save) stay.
    after: (Vec<Entry>, Vec<Vec<String>>, Vec<FolderRecord>),
}

/// Why a folder name is refused, in words for the inline editor.
pub fn validate_folder_name(name: &str) -> Result<String, String> {
    let n = name.trim();
    if n.is_empty() {
        return Err("A folder needs a name.".into());
    }
    if n.chars().count() > 64 {
        return Err("Folder names are at most 64 characters.".into());
    }
    if n.contains('/') || n.contains('\\') {
        return Err("Folder names can't contain / or \\.".into());
    }
    if n == "." || n == ".." {
        return Err("Choose another name.".into());
    }
    if n.chars().any(char::is_control) {
        return Err("Folder names can't contain control characters.".into());
    }
    Ok(n.to_string())
}

#[derive(Debug)]
pub enum Error {
    Io(PathBuf, std::io::Error),
    Parse(PathBuf, String),
    /// The operation was refused (name clash, bad name, impossible move); nothing was written.
    Invalid(String),
    /// The file was written by a newer MyTerm and is never overwritten by this build.
    ReadOnly(PathBuf),
    /// Another MyTerm (or an edit by hand) changed the file since this one read it, and the change here clashes
    /// with that one (the same session edited on both sides, or edited there and deleted here). Nothing was written;
    /// the other change wins and this one is refused (F-SEC-1: never a silent overwrite).
    Conflict(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(p, e) => write!(f, "{}: {e}", p.display()),
            Error::Parse(p, e) => write!(f, "{}: {e}", p.display()),
            Error::Invalid(why) => f.write_str(why),
            Error::ReadOnly(p) => write!(
                f,
                "{} was saved by a newer MyTerm; it is shown read-only and not changed",
                p.display()
            ),
            Error::Conflict(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for Error {}

/// Where a copy offered for restore comes from (APP-104).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreFrom {
    /// `<file>.bak`: the file as it was before its last save.
    Backup(PathBuf),
    /// A daily snapshot in `backups/<file>/`.
    Snapshot(PathBuf),
}

/// A copy of a store file that reads (APP-104, REG-013), offered for restore. It holds the bytes that were checked, so
/// what is restored is exactly what was offered.
#[derive(Clone)]
pub struct Restore {
    pub from: RestoreFrom,
    /// When the copy was written: the snapshot's time, or the `.bak`'s modification time.
    pub taken: Option<std::time::SystemTime>,
    /// How many items it holds: saved sessions in sessions.toml, workspaces in workspaces.toml.
    pub items: usize,
    bytes: Vec<u8>,
}

impl Restore {
    /// Puts this copy in place of the store file `path` (APP-104): the file as it is now is kept beside it as
    /// `<name>.before-restore-<UTC time>`, never deleted; a missing file is refused. Returns where it was kept. The
    /// caller loads the file again.
    pub fn put_over(&self, path: &Path) -> std::io::Result<PathBuf> {
        myterm_paths::store::replace_keeping(path, &self.bytes)
    }

    /// The bytes that were checked: what [`Restore::put_over`] writes.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl std::fmt::Debug for Restore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Restore")
            .field("from", &self.from)
            .field("taken", &self.taken)
            .field("items", &self.items)
            .field("bytes", &self.bytes.len())
            .finish()
    }
}

/// The copy to offer when the sessions file `path` can't be read (APP-104): the `.bak` beside it when it reads (the
/// newest copy: the file before its last save), else the newest daily snapshot whose checksum matches and that reads
/// as a sessions file (a snapshot of a file that was already damaged has a good checksum). `None`: nothing to offer.
/// Reads the copies, so only for a file that failed to load.
pub fn restore_candidate(path: &Path) -> Option<Restore> {
    if let Some(r) = bak_copy(path, sessions_in) {
        return Some(r);
    }
    myterm_paths::store::snapshots(path)
        .ok()?
        .iter()
        .find_map(|s| snapshot_copy(s, sessions_in))
}

/// Every copy of the sessions file `path` that [`Store::load`] reads (APP-104, Settings → Security): the `.bak`
/// first, then the daily snapshots whose checksum matches and that parse, newest first. Its first item is what
/// [`restore_candidate`] offers. Reads every copy, so call it off the UI thread.
pub fn restore_choices(path: &Path) -> Vec<Restore> {
    copies(path, sessions_in)
}

/// How many items a store file's bytes hold, `None` when they don't read as that file.
pub type Count = fn(&Path, &[u8]) -> Option<usize>;

/// The saved sessions in bytes of a sessions file.
fn sessions_in(p: &Path, b: &[u8]) -> Option<usize> {
    parse_file(p, b).ok().map(|f| f.sessions.len())
}

/// Every copy of the store file `path` that `count` reads: the `.bak` first, then the daily snapshots whose checksum
/// matches, newest first.
pub fn copies(path: &Path, count: Count) -> Vec<Restore> {
    let snapshots = myterm_paths::store::snapshots(path).unwrap_or_default();
    bak_copy(path, count)
        .into_iter()
        .chain(snapshots.iter().filter_map(|s| snapshot_copy(s, count)))
        .collect()
}

/// The `.bak` beside `path`, if `count` reads it.
fn bak_copy(path: &Path, count: Count) -> Option<Restore> {
    let bak = myterm_paths::store::backup_path(path);
    let bytes = myterm_paths::store::read(&bak).ok()??;
    let items = count(&bak, &bytes)?;
    let taken = std::fs::metadata(&bak).and_then(|m| m.modified()).ok();
    Some(Restore {
        from: RestoreFrom::Backup(bak),
        taken,
        items,
        bytes,
    })
}

/// A daily snapshot, if its checksum matches and `count` reads it.
fn snapshot_copy(s: &myterm_paths::store::Snapshot, count: Count) -> Option<Restore> {
    let bytes = myterm_paths::store::read_snapshot(s).ok()?;
    let items = count(&s.path, &bytes)?;
    Some(Restore {
        from: RestoreFrom::Snapshot(s.path.clone()),
        taken: Some(s.taken),
        items,
        bytes,
    })
}

/// The directory of `sessions.toml`, `settings.toml`, `tunnels.toml`, `credentials.toml` and certificate pins:
/// macOS `~/Library/Application Support/MyTerm`, Windows `%APPDATA%\MyTerm`, Linux `$XDG_CONFIG_HOME/MyTerm`,
/// or `<exe dir>/data/config` in portable mode. Resolved by `MyTerm-paths` (APP-101), the only place that knows.
pub fn data_dir() -> Option<PathBuf> {
    myterm_paths::config_dir()
}

/// Whether the data directory may be written (`Err(reason)`: a portable folder on read-only media).
pub fn data_writable() -> Result<(), String> {
    myterm_paths::ensure_writable()
}

fn new_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("s-{nanos:x}-{:x}", COUNTER.fetch_add(1, Ordering::Relaxed))
}

impl Store {
    /// Loads `path`; a missing file is an empty store. A damaged file is an error (never silently overwritten, REG-013).
    pub fn load(path: impl Into<PathBuf>) -> Result<Store, Error> {
        let path = path.into();
        let bytes =
            myterm_paths::store::read_for_load(&path).map_err(|e| Error::Io(path.clone(), e))?;
        let (version, state, secret_findings) = match &bytes {
            Some(b) => {
                let text = std::str::from_utf8(b)
                    .map_err(|e| Error::Parse(path.clone(), e.to_string()))?;
                let mut doc: toml_edit::DocumentMut = text
                    .parse::<toml_edit::DocumentMut>()
                    .map_err(|e| Error::Parse(path.clone(), e.to_string()))?;
                let secrets = linked::scan_sessions(&mut doc, true);
                let cleaned = doc.to_string();
                let file = parse_file(&path, cleaned.as_bytes())?;
                let version = file.version;
                let state = file_state(file);
                (version, state, secrets)
            }
            None => (0, State::default(), Vec::new()),
        };
        Ok(Store {
            path,
            base: state.clone(),
            entries: state.entries,
            folders: state.folders,
            folder_records: state.folder_records,
            read_only: version > FILE_VERSION,
            locked: None,
            revision: next_revision(),
            disk: myterm_paths::store::Fingerprint::of(bytes.as_deref()),
            on_disk: None,
            secret_findings,
        })
    }

    /// Puts `r` in place of the sessions file at `path` and loads it (APP-104): only while that file still doesn't
    /// parse (checked again under the writers' lock); the damaged file is kept beside it as `<name>.damaged-<UTC
    /// time>`, never deleted. Returns the loaded store and where the damaged file is.
    pub fn restore(path: impl Into<PathBuf>, r: &Restore) -> Result<(Store, PathBuf), Error> {
        let path = path.into();
        let kept = myterm_paths::store::replace_damaged(&path, &r.bytes, |b| {
            parse_file(&path, b).is_err()
        })
        .map_err(|e| Error::Io(path.clone(), e))?;
        Ok((Store::load(&path)?, kept))
    }

    /// Puts the chosen copy `r` in place of the sessions file at `path` and loads it (APP-104, Settings → Security),
    /// whatever the file holds now: it is kept beside it as `<name>.before-restore-<UTC time>`, never deleted. A
    /// missing file is refused. Returns the loaded store and where the previous file is.
    pub fn restore_over(path: impl Into<PathBuf>, r: &Restore) -> Result<(Store, PathBuf), Error> {
        let path = path.into();
        let kept = myterm_paths::store::replace_keeping(&path, &r.bytes)
            .map_err(|e| Error::Io(path.clone(), e))?;
        Ok((Store::load(&path)?, kept))
    }

    /// Refuses every later change with `why` ([`Error::Invalid`]); nothing is written. For a data folder that
    /// can't be written (portable mode on read-only media).
    pub fn lock(&mut self, why: impl Into<String>) {
        self.locked = Some(why.into());
    }

    /// The reason given to [`Store::lock`], if any.
    pub fn locked(&self) -> Option<&str> {
        self.locked.as_deref()
    }

    fn writable(&self) -> Result<(), Error> {
        if self.read_only {
            return Err(Error::ReadOnly(self.path.clone()));
        }
        match &self.locked {
            Some(why) => Err(Error::Invalid(why.clone())),
            None => Ok(()),
        }
    }

    /// Whether the file came from a newer MyTerm (every change is refused with [`Error::ReadOnly`]).
    pub fn read_only(&self) -> bool {
        self.read_only
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The mutable entry with this id, if present; the caller saves the store (TERM-110 title policy, etc.).
    pub fn entry_mut(&mut self, id: &str) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|e| e.id == id)
    }

    /// Changes whenever the store changes (or is reloaded); equal revisions mean equal content.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Inline secrets found when the file was loaded or stripped during an edit: session id and key name,
    /// never the value. The caller should show these as a warning.
    pub fn secret_findings(&self) -> &[linked::SecretFinding] {
        &self.secret_findings
    }

    /// Adds a session (a fresh id is assigned) and saves. Returns the id.
    pub fn add(&mut self, mut entry: Entry) -> Result<String, Error> {
        self.writable()?;
        entry.id = new_id();
        entry.origin = Origin::Saved;
        let id = entry.id.clone();
        self.entries.push(entry);
        self.revision = next_revision();
        if let Err(e) = self.save() {
            self.entries.pop();
            self.adopt_disk();
            return Err(e);
        }
        Ok(id)
    }

    /// Adds imported entries keeping their stable ids, skipping ids already present (re-import is idempotent).
    /// Returns (added, already_present).
    pub fn import(&mut self, entries: Vec<Entry>) -> Result<(usize, usize), Error> {
        self.import_counting(entries)
            .map(|r| (r.added, r.duplicates))
    }

    /// [`Store::import`], also counting entries whose log settings were neutralised (absolute folder, append).
    pub fn import_counting(&mut self, entries: Vec<Entry>) -> Result<Imported, Error> {
        self.writable()?;
        let before = self.entries.len();
        let mut added = 0;
        let mut dup = 0;
        let mut log_reset = 0;
        for mut e in entries {
            if e.log.neutralise_for_import() {
                log_reset += 1;
            }
            if e.id.is_empty() {
                e.id = new_id();
            }
            if self.entries.iter().any(|x| x.id == e.id) {
                dup += 1;
                continue;
            }
            e.origin = Origin::Saved;
            self.entries.push(e);
            added += 1;
        }
        if added > 0 {
            self.revision = next_revision();
            if let Err(e) = self.save() {
                self.entries.truncate(before);
                self.adopt_disk();
                return Err(e);
            }
        }
        Ok(Imported {
            added,
            duplicates: dup,
            log_reset,
        })
    }

    /// What [`Store::import_counting`] would do with `entries`, changing nothing: the summary shown before an import
    /// is saved (RC1 S12.01). `folders`: the distinct folders the new sessions go in, sorted (the top level not listed).
    pub fn import_preview(&self, entries: &[Entry]) -> ImportPreview {
        let mut seen: std::collections::HashSet<&str> =
            self.entries.iter().map(|e| e.id.as_str()).collect();
        let mut folders = std::collections::BTreeSet::new();
        let mut out = ImportPreview::default();
        for e in entries {
            if !e.id.is_empty() && !seen.insert(e.id.as_str()) {
                out.counts.duplicates += 1;
                continue;
            }
            if e.log.clone().neutralise_for_import() {
                out.counts.log_reset += 1;
            }
            out.counts.added += 1;
            if !e.folder.is_empty() {
                folders.insert(e.folder.clone());
            }
        }
        out.folders = folders.into_iter().collect();
        out
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// Loads every session in a linked TOML tree (`[[session]]` files, one per session, ids kept)
    /// and returns them marked [`Origin::Linked`]. The shared files are the truth: entries are
    /// read-only on this machine and must never be written back into `sessions.toml`. Malformed
    /// files are refused (REG-025).
    pub fn load_linked_entries(dir: &Path) -> Result<Vec<Entry>, Error> {
        let mut entries = linked::import_tree(dir)?;
        for e in &mut entries {
            e.origin = Origin::Linked;
        }
        Ok(entries)
    }

    /// Replaces the entry with the same id and saves. Returns false (nothing written) if the id is unknown
    /// or the entry is equal to the stored one (no-op, file bytes untouched). A purely scalar change is
    /// applied losslessly (temp + rename, comments/key order/unknown keys preserved). If a complex field
    /// (ssh, serial, desktop, legacy, log, paste, highlight, term_settings) changed, falls back to a full
    /// re-serialization: the entry is updated but this file's comments are not preserved. Nothing is
    /// written only when the entry is unknown.
    pub fn update(&mut self, entry: Entry) -> Result<bool, Error> {
        if let Some(ok) = self.try_update_lossless(&entry)? {
            return Ok(ok);
        }
        self.update_reserialize(entry)
    }

    /// Returns Some(ok) when applied losslessly (false = unknown id or no changes), None when a full
    /// re-serialization is needed (file changed on disk, or a complex field changed). A complex-field
    /// change is not an error here: update() falls back to update_reserialize, which updates the entry
    /// but does not preserve this file's comments.
    fn try_update_lossless(&mut self, entry: &Entry) -> Result<Option<bool>, Error> {
        self.writable()?;
        let Some(old) = self.entries.iter().find(|e| e.id == entry.id).cloned() else {
            return Ok(Some(false));
        };
        // No-op: entry equal to the stored one, write nothing.
        if old == *entry {
            return Ok(Some(false));
        };
        let disk_bytes = match std::fs::read(&self.path) {
            Ok(b) => b,
            Err(_) => return Ok(None),
        };
        if myterm_paths::store::Fingerprint::of(Some(&disk_bytes)) != self.disk {
            return Ok(None);
        }
        match scalar_changes(&old, entry) {
            Ok(None) => Ok(Some(false)),
            Ok(Some(changes)) => {
                let found = linked::edit_session(&self.path, &entry.id, |table| {
                    for (key, diff) in &changes {
                        match diff {
                            Some(diff) => match diff {
                                linked::FieldValue::String(v) => linked::set_string(table, key, v),
                                linked::FieldValue::Int(v) => linked::set_u64(table, key, *v),
                                linked::FieldValue::Bool(v) => linked::set_bool(table, key, *v),
                                linked::FieldValue::List(v) => {
                                    linked::set_string_list(table, key, v.clone())
                                }
                            },
                            None => linked::remove_key(table, key),
                        }
                    }
                    Ok(())
                })?;
                self.secret_findings.extend(found);
                self.reload_from_disk()?;
                Ok(Some(true))
            }
            // Complex (non-scalar) field changed: cannot edit losslessly. Return None so
            // update() falls back to update_reserialize (full re-serialization).
            Err(_) => Ok(None),
        }
    }

    fn update_reserialize(&mut self, entry: Entry) -> Result<bool, Error> {
        self.writable()?;
        let Some(slot) = self.entries.iter_mut().find(|e| e.id == entry.id) else {
            return Ok(false);
        };
        let old = std::mem::replace(
            slot,
            Entry {
                origin: Origin::Saved,
                ..entry
            },
        );
        self.revision = next_revision();
        if let Err(e) = self.save() {
            if let Some(slot) = self.entries.iter_mut().find(|e| e.id == old.id) {
                *slot = old;
            }
            self.adopt_disk();
            return Err(e);
        }
        Ok(true)
    }

    fn reload_from_disk(&mut self) -> Result<(), Error> {
        let bytes = std::fs::read(&self.path).map_err(|e| Error::Io(self.path.clone(), e))?;
        let file = parse_file(&self.path, &bytes)?;
        if file.version > FILE_VERSION {
            return Err(Error::ReadOnly(self.path.clone()));
        }
        let state = file_state(file);
        self.entries = state.entries.clone();
        self.folders = state.folders.clone();
        self.folder_records = state.folder_records.clone();
        self.base = state;
        self.disk = myterm_paths::store::Fingerprint::of(Some(&bytes));
        self.revision = next_revision();
        Ok(())
    }

    /// Copies a session as "<name> (copy)" next to the original. Returns the new id.
    pub fn duplicate(&mut self, id: &str) -> Result<Option<String>, Error> {
        let Some(mut e) = self.get(id).cloned() else {
            return Ok(None);
        };
        e.name = format!("{} (copy)", e.name);
        self.add(e).map(Some)
    }

    /// Distinct folder paths (every prefix included), sorted, for folder pickers and the tree.
    pub fn folders(&self) -> Vec<Vec<String>> {
        // A set, not `Vec::contains`: 10,000 sessions in 800 folders must not cost 10⁷ comparisons (R1 F3).
        let mut out: std::collections::BTreeSet<&[String]> = std::collections::BTreeSet::new();
        let paths = self
            .folders
            .iter()
            .map(Vec::as_slice)
            .chain(self.entries.iter().map(|e| e.folder.as_slice()));
        for f in paths {
            for n in 1..=f.len() {
                if !out.insert(&f[..n]) {
                    // Every shorter prefix of a known path is known too.
                    if out.contains(f) {
                        break;
                    }
                }
            }
        }
        out.into_iter().map(<[String]>::to_vec).collect()
    }

    /// Renames the folder at `path` (last component) for every session inside it, sub-folders included.
    /// Returns how many sessions moved.
    /// Refuses to rename onto an existing sibling (it would silently merge two folders, SESSION_TREE_R1 F6).
    pub fn rename_folder(&mut self, path: &[String], new_name: &str) -> Result<usize, Error> {
        let n = self.in_folder(path).len();
        match self.apply(Op::RenameFolder {
            path: path.to_vec(),
            name: new_name.to_string(),
        }) {
            Ok(Some(_)) => Ok(n),
            Ok(None) => Ok(0),
            Err(e) => Err(e),
        }
    }

    /// Moves sessions into `folder` (drag and drop, "Move to…"). Only `folder` changes on each entry.
    pub fn move_to(&mut self, ids: &[String], folder: &[String]) -> Result<usize, Error> {
        let n = self
            .entries
            .iter()
            .filter(|e| ids.contains(&e.id) && e.folder != folder)
            .count();
        self.apply(Op::Move {
            ids: ids.to_vec(),
            folder: folder.to_vec(),
        })?;
        Ok(n)
    }

    fn folder_exists(&self, path: &[String]) -> bool {
        path.is_empty()
            || self.folders.iter().any(|f| f.starts_with(path))
            || self.entries.iter().any(|e| e.folder.starts_with(path))
    }

    /// Applies one operation and saves once. `Ok(None)`: nothing to do (no write). `Ok(Some(undo))`: done.
    pub fn apply(&mut self, op: Op) -> Result<Option<Undo>, Error> {
        self.writable()?;
        let mut undo = Undo {
            entries: self.entries.clone(),
            folders: self.folders.clone(),
            folder_records: self.folder_records.clone(),
            after: Default::default(),
        };
        let changed = match self.apply_in_memory(op) {
            Ok(changed) => changed,
            Err(e) => {
                // A refused part of a batch may follow parts already applied in memory.
                self.entries = undo.entries;
                self.folders = undo.folders;
                self.folder_records = undo.folder_records;
                return Err(e);
            }
        };
        if !changed {
            return Ok(None);
        }
        self.folders.sort();
        self.folders.dedup();
        self.revision = next_revision();
        undo.after = (
            self.entries.clone(),
            self.folders.clone(),
            self.folder_records.clone(),
        );
        if let Err(e) = self.save() {
            self.entries = undo.entries;
            self.folders = undo.folders;
            self.folder_records = undo.folder_records;
            self.adopt_disk();
            return Err(e);
        }
        // Best effort: the session file is saved; the trash is a local convenience and never blocks it.
        Self::record_deletions(
            &self.path,
            &undo.entries,
            &undo.folder_records,
            &self.entries,
            &self.folder_records,
        );
        Ok(Some(undo))
    }

    /// The change itself, without saving: `Ok(false)` = nothing to do.
    fn apply_in_memory(&mut self, op: Op) -> Result<bool, Error> {
        let invalid = |s: &str| Err(Error::Invalid(s.to_string()));
        Ok(match op {
            Op::CreateFolder(path) => {
                let Some((name, parent)) = path.split_last() else {
                    return invalid("Choose where the folder goes.");
                };
                let name = validate_folder_name(name).map_err(Error::Invalid)?;
                if !self.folder_exists(parent) {
                    return invalid("The parent folder no longer exists.");
                }
                let mut full = parent.to_vec();
                full.push(name);
                if self.folder_exists(&full) {
                    return Err(Error::Invalid(format!(
                        "A folder named \"{}\" already exists here.",
                        full.last().map(String::as_str).unwrap_or_default()
                    )));
                }
                self.folders.push(full.clone());
                self.folder_records.push(FolderRecord {
                    path: full,
                    highlight_rules: None,
                    fields: BTreeMap::new(),
                });
                true
            }
            Op::RenameFolder { path, name } => {
                if path.is_empty() || !self.folder_exists(&path) {
                    return invalid("That folder no longer exists.");
                }
                let name = validate_folder_name(&name).map_err(Error::Invalid)?;
                if path.last() == Some(&name) {
                    return Ok(false);
                }
                let mut target = path[..path.len() - 1].to_vec();
                target.push(name.clone());
                if self.folder_exists(&target) {
                    return Err(Error::Invalid(format!(
                        "A folder named \"{name}\" already exists here; rename it first or move the sessions instead."
                    )));
                }
                let at = path.len() - 1;
                for e in &mut self.entries {
                    if e.folder.starts_with(&path) {
                        e.folder[at] = name.clone();
                    }
                }
                for f in &mut self.folders {
                    if f.starts_with(&path) {
                        f[at] = name.clone();
                    }
                }
                for r in &mut self.folder_records {
                    if r.path.starts_with(&path) {
                        r.path[at] = name.clone();
                    }
                }
                true
            }
            Op::Move { ids, folder } => {
                if !self.folder_exists(&folder) {
                    return invalid("The target folder no longer exists.");
                }
                let mut n = 0;
                for e in &mut self.entries {
                    if ids.contains(&e.id) && e.folder != folder {
                        e.folder = folder.clone();
                        // Arrives after the arranged sessions, by name (issue #228).
                        e.order = None;
                        n += 1;
                    }
                }
                n > 0
            }
            Op::Arrange { folder, ids } => {
                if !self.folder_exists(&folder) {
                    return invalid("The target folder no longer exists.");
                }
                let mut changed = false;
                for e in &mut self.entries {
                    let place = ids.iter().position(|id| *id == e.id).map(|p| p as u32);
                    if place.is_some() && e.folder != folder {
                        e.folder = folder.clone();
                        changed = true;
                    }
                    if e.folder == folder && e.order != place {
                        e.order = place;
                        changed = true;
                    }
                }
                changed
            }
            Op::SortByName(folder) => {
                let mut changed = false;
                for e in &mut self.entries {
                    if e.folder == folder && e.order.is_some() {
                        e.order = None;
                        changed = true;
                    }
                }
                changed
            }
            Op::MoveFolder { path, parent } => {
                if path.is_empty() || !self.folder_exists(&path) {
                    return invalid("That folder no longer exists.");
                }
                if parent.starts_with(&path) {
                    return invalid("A folder can't move into itself.");
                }
                if !self.folder_exists(&parent) {
                    return invalid("The target folder no longer exists.");
                }
                if path[..path.len() - 1] == parent[..] {
                    return Ok(false); // dropped on its own parent: no write (R1 §2.2)
                }
                let mut target = parent.clone();
                target.push(path[path.len() - 1].clone());
                if self.folder_exists(&target) {
                    return Err(Error::Invalid(format!(
                        "A folder named \"{}\" already exists there.",
                        target.last().map(String::as_str).unwrap_or_default()
                    )));
                }
                let rebase = |p: &mut Vec<String>| {
                    if p.starts_with(&path) {
                        let rest = p[path.len()..].to_vec();
                        *p = target.iter().cloned().chain(rest).collect();
                    }
                };
                self.entries.iter_mut().for_each(|e| rebase(&mut e.folder));
                self.folders.iter_mut().for_each(rebase);
                self.folder_records
                    .iter_mut()
                    .for_each(|r| rebase(&mut r.path));
                // Keep the moved folder even if it has no sessions.
                if !self.folders.contains(&target) {
                    self.folders.push(target.clone());
                }
                true
            }
            Op::SetFolderRules { path, rules } => {
                if path.is_empty() {
                    return invalid("Choose the folder its rules apply to.");
                }
                if !self.folder_exists(&path) {
                    return invalid("That folder no longer exists.");
                }
                match self.folder_records.iter_mut().find(|r| r.path == path) {
                    Some(r) => {
                        if r.highlight_rules == rules {
                            return Ok(false);
                        }
                        r.highlight_rules = rules;
                    }
                    None => self.folder_records.push(FolderRecord {
                        path: path.clone(),
                        highlight_rules: rules,
                        fields: BTreeMap::new(),
                    }),
                }
                true
            }
            Op::Ungroup(path) => {
                if path.is_empty() || !self.folder_exists(&path) {
                    return invalid("That folder no longer exists.");
                }
                let at = path.len() - 1;
                // A sub-folder that would land next to a same-named sibling is refused, never merged (R1 §1.5).
                let parent = &path[..at];
                let children: std::collections::BTreeSet<&String> = self
                    .folders
                    .iter()
                    .chain(self.entries.iter().map(|e| &e.folder))
                    .filter(|p| p.len() > path.len() && p.starts_with(&path))
                    .map(|p| &p[path.len()])
                    .collect();
                for child in children {
                    let mut target = parent.to_vec();
                    target.push(child.clone());
                    if self.folder_exists(&target) {
                        let at_name = if parent.is_empty() {
                            "The top level".to_string()
                        } else {
                            parent.join(" / ")
                        };
                        return Err(Error::Invalid(format!(
                            "{at_name} already has a folder named \"{child}\"; rename one of them first."
                        )));
                    }
                }
                for e in &mut self.entries {
                    if e.folder.starts_with(&path) {
                        // The folder's own sessions join the parent's: they follow its arranged ones by name.
                        if e.folder == path {
                            e.order = None;
                        }
                        e.folder.remove(at);
                    }
                }
                self.folders.retain(|f| f != &path);
                for f in &mut self.folders {
                    if f.starts_with(&path) {
                        f.remove(at);
                    }
                }
                self.folder_records.retain(|r| r.path != path);
                for r in &mut self.folder_records {
                    if r.path.starts_with(&path) {
                        r.path.remove(at);
                    }
                }
                true
            }
            Op::DeleteFolder(path) => {
                if path.is_empty() || !self.folder_exists(&path) {
                    return invalid("That folder no longer exists.");
                }
                self.entries.retain(|e| !e.folder.starts_with(&path));
                self.folders.retain(|f| !f.starts_with(&path));
                self.folder_records.retain(|r| !r.path.starts_with(&path));
                true
            }
            Op::DeleteSessions(ids) => {
                let before = self.entries.len();
                self.entries.retain(|e| !ids.contains(&e.id));
                self.entries.len() != before
            }
            Op::RenameSession { id, name } => {
                let name = name.trim();
                if name.is_empty() {
                    return invalid("A session needs a name.");
                }
                let Some(e) = self.entries.iter_mut().find(|e| e.id == id) else {
                    return invalid("That session no longer exists.");
                };
                if e.name == name {
                    return Ok(false);
                }
                e.name = name.to_string();
                true
            }
            Op::Batch(ops) => {
                let mut changed = false;
                for op in ops {
                    changed |= self.apply_in_memory(op)?;
                }
                changed
            }
        })
    }

    /// Restores the state before an operation, in one write. Only what the operation changed is reverted: changes
    /// merged in from another MyTerm since then stay. Refused ([`Error::Conflict`]) when one of them touched the
    /// same session.
    pub fn undo(&mut self, undo: Undo) -> Result<(), Error> {
        self.writable()?;
        let before_entries = self.entries.clone();
        let entries =
            myterm_paths::store::merge_keyed(&undo.after.0, &undo.entries, &self.entries, |e| {
                e.id.as_str()
            })
            .map_err(|ids| {
                Error::Conflict(format!(
                    "Can't undo: {} changed since, in another MyTerm window or by hand.",
                    self.names(&ids)
                ))
            })?;
        // The folders are the explicit ones (the records' paths); the tree shows implied prefixes too. Undo merges
        // them three-way so folders the operation removed come back and concurrent additions stay.
        let folder_records =
            merge_records_undo(&undo.folder_records, &undo.after.2, &self.folder_records);
        let folders: Vec<Vec<String>> = folder_records.iter().map(|r| r.path.clone()).collect();
        let redo = (
            std::mem::replace(&mut self.entries, entries),
            std::mem::replace(&mut self.folders, folders),
            std::mem::replace(&mut self.folder_records, folder_records),
        );
        self.revision = next_revision();
        if let Err(e) = self.save() {
            (self.entries, self.folders, self.folder_records) = redo;
            self.adopt_disk();
            return Err(e);
        }
        let restored: Vec<String> = undo
            .entries
            .iter()
            .filter(|a| {
                self.entries.iter().any(|c| c.id == a.id)
                    && !before_entries.iter().any(|b| b.id == a.id)
            })
            .map(|a| a.id.clone())
            .collect();
        if !restored.is_empty() {
            let mut t = self.trash();
            for id in restored {
                t.remove(&id);
            }
        }
        Ok(())
    }

    /// Ids of every session in `path` and its sub-folders (for "Open all" and folder delete confirmation).
    pub fn in_folder(&self, path: &[String]) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| e.folder.starts_with(path))
            .map(|e| e.id.clone())
            .collect()
    }

    pub fn remove(&mut self, id: &str) -> Result<bool, Error> {
        self.writable()?;
        let before = self.entries.len();
        let snapshot = self.entries.clone();
        self.entries.retain(|e| e.id != id);
        let removed = self.entries.len() != before;
        if removed {
            self.revision = next_revision();
            if let Err(e) = self.save() {
                self.entries = snapshot;
                self.adopt_disk();
                return Err(e);
            }
        }
        Ok(removed)
    }

    fn trash(&self) -> trash::Trash {
        trash::open(trash::Trash::path_for(&self.path))
    }

    fn folder_id(path: &[String]) -> String {
        format!("folder:{}", path.join("/"))
    }

    fn ensure_folder(
        folders: &mut Vec<Vec<String>>,
        records: &mut Vec<FolderRecord>,
        path: &[String],
    ) {
        let mut prefix: Vec<String> = Vec::new();
        for part in path {
            prefix.push(part.clone());
            if !folders.iter().any(|f| f == &prefix) {
                folders.push(prefix.clone());
                if !records.iter().any(|r| r.path == prefix) {
                    records.push(FolderRecord {
                        path: prefix.clone(),
                        highlight_rules: None,
                        fields: BTreeMap::new(),
                    });
                }
            }
        }
        folders.sort();
        folders.dedup();
    }

    /// Records what `before` lost by this operation in the trash, keeping UUIDs and parent paths (SESS-119).
    /// Best effort: the session file itself is already saved.
    fn record_deletions(
        path: &Path,
        before_entries: &[Entry],
        before_records: &[FolderRecord],
        after_entries: &[Entry],
        after_records: &[FolderRecord],
    ) {
        let mut t = trash::open(trash::Trash::path_for(path));
        let deleted_sessions: Vec<&Entry> = before_entries
            .iter()
            .filter(|b| !after_entries.iter().any(|a| a.id == b.id))
            .collect();
        let deleted_folders: Vec<&FolderRecord> = before_records
            .iter()
            .filter(|b| !after_records.iter().any(|a| a.path == b.path))
            .collect();
        let now = trash::now_unix();
        for e in &deleted_sessions {
            let Ok(payload) = serde_json::to_value(e) else {
                continue;
            };
            let _ = t.add(trash::Entry {
                id: e.id.clone(),
                kind: trash::Kind::Session,
                name: e.name.clone(),
                deleted_at: now,
                parent: Some(e.folder.clone()),
                children: Vec::new(),
                payload,
            });
        }
        for f in &deleted_folders {
            let mut children: Vec<String> = deleted_sessions
                .iter()
                .filter(|e| e.folder.starts_with(&f.path))
                .map(|e| e.id.clone())
                .collect();
            children.extend(
                deleted_folders
                    .iter()
                    .filter(|g| g.path.starts_with(&f.path) && g.path != f.path)
                    .map(|g| Self::folder_id(&g.path)),
            );
            children.sort();
            children.dedup();
            let Ok(payload) = serde_json::to_value(f) else {
                continue;
            };
            let _ = t.add(trash::Entry {
                id: Self::folder_id(&f.path),
                kind: trash::Kind::Folder,
                name: f.path.last().cloned().unwrap_or_default(),
                deleted_at: now,
                parent: None,
                children,
                payload,
            });
        }
    }

    /// Restores one deleted object (and, for a folder, everything deleted with it) from the trash by UUID.
    /// `Ok(None)` when the id isn't in the trash or is already in the store; a missing parent folder means root.
    pub fn restore_deleted(&mut self, id: &str) -> Result<Option<trash::Entry>, Error> {
        let mut t = self.trash();
        let Some(entry) = t.find(id).cloned() else {
            return Ok(None);
        };
        if self.entries.iter().any(|e| e.id == id) {
            return Ok(None);
        }
        self.restore_trash(&mut t, id, 0)?;
        self.revision = next_revision();
        self.save()?;
        Ok(Some(entry))
    }

    fn restore_trash(
        &mut self,
        t: &mut trash::Trash,
        id: &str,
        depth: usize,
    ) -> Result<bool, Error> {
        if depth > 64 {
            return Err(Error::Invalid(
                "The trash nesting is too deep to restore.".into(),
            ));
        }
        let Some(entry) = t.find(id).cloned() else {
            return Ok(false);
        };
        match entry.kind {
            trash::Kind::Session => {
                let mut e: Entry =
                    serde_json::from_value(entry.payload.clone()).map_err(|err| {
                        Error::Invalid(format!(
                            "The trash entry can't be read back as a session: {err}"
                        ))
                    })?;
                if !e.folder.is_empty() && !self.folder_exists(&e.folder) {
                    e.folder.clear();
                }
                if self.entries.iter().any(|x| x.id == e.id) {
                    t.remove(id);
                    return Ok(false);
                }
                self.entries.push(e);
                t.remove(id);
                Ok(true)
            }
            trash::Kind::Folder => {
                let rec: FolderRecord =
                    serde_json::from_value(entry.payload.clone()).map_err(|err| {
                        Error::Invalid(format!(
                            "The trash entry can't be read back as a folder: {err}"
                        ))
                    })?;
                Self::ensure_folder(&mut self.folders, &mut self.folder_records, &rec.path);
                let mut ids: Vec<String> = entry.children.clone();
                ids.extend(
                    t.entries()
                        .iter()
                        .filter(|e| {
                            e.kind == trash::Kind::Session
                                && e.parent.as_deref() == Some(rec.path.as_slice())
                        })
                        .map(|e| e.id.clone()),
                );
                ids.sort();
                ids.dedup();
                for child in ids {
                    self.restore_trash(t, &child, depth + 1)?;
                }
                t.remove(id);
                Ok(true)
            }
            trash::Kind::Tunnel | trash::Kind::Template => Err(Error::Invalid(format!(
                "The trash has a {} that this build doesn't restore yet.",
                entry.kind.label()
            ))),
        }
    }

    /// Writes the file (atomic, durable, 0600, previous version kept as `.bak`; `myterm_paths::store`). If another
    /// MyTerm changed the file since this store read or wrote it, both changes are merged by session id and folder
    /// path and the store takes the merged state; a clash is refused with [`Error::Conflict`] and nothing is written.
    pub fn save(&mut self) -> Result<(), Error> {
        self.writable()?;
        let path = self.path.clone();
        let io = |e| Error::Io(path.clone(), e);
        let mut merged: Option<State> = None;
        let mut clash: Option<(State, myterm_paths::store::Fingerprint)> = None;
        let disk = myterm_paths::store::save_checked(&self.path, self.disk, true, |on_disk| {
            use myterm_paths::store::OnDisk;
            let theirs = match on_disk {
                OnDisk::Unchanged | OnDisk::Changed(None) => None,
                OnDisk::Changed(Some(b)) => {
                    let fp = myterm_paths::store::Fingerprint::of(Some(&b));
                    let file = parse_file(&path, &b).map_err(|e| {
                        Error::Conflict(format!(
                            "{} was changed outside this window and can't be read now ({e}); nothing was saved and the file was left as it is.",
                            path.display()
                        ))
                    })?;
                    if file.version > FILE_VERSION {
                        return Err(Error::ReadOnly(path.clone()));
                    }
                    Some((file_state(file), fp))
                }
            };
            let state = match theirs {
                None => State {
                    entries: self.entries.clone(),
                    folders: self.folders.clone(),
                    folder_records: self.folder_records.clone(),
                },
                Some((t, fp)) => {
                    let entries = myterm_paths::store::merge_keyed(
                        &self.base.entries,
                        &self.entries,
                        &t.entries,
                        |e| e.id.as_str(),
                    )
                    .map_err(|ids| {
                        clash = Some((t.clone(), fp));
                        Error::Conflict(format!(
                            "Not saved: {} was also changed in another MyTerm window (or by hand) at the same time. That version was kept; make the change again.",
                            self.names(&ids)
                        ))
                    })?;
                    let folders = myterm_paths::store::merge_set(
                        &self.base.folders,
                        &self.folders,
                        &t.folders,
                    );
                    let folder_records = merge_records(&self.folder_records, &t.folder_records);
                    State {
                        entries,
                        folders,
                        folder_records,
                    }
                }
            };
            let text = file_text(&state).map_err(|e| Error::Parse(path.clone(), e))?;
            linked::assert_no_secrets(&text).map_err(Error::Invalid)?;
            merged = Some(state);
            Ok::<_, Error>(text.into_bytes())
        });
        let disk = match disk {
            Ok(d) => d,
            Err(Error::Io(_, e)) => return Err(io(e)),
            Err(e) => {
                self.on_disk = clash;
                return Err(e);
            }
        };
        let state = merged.unwrap_or_default();
        if state.entries != self.entries
            || state.folders != self.folders
            || state.folder_records != self.folder_records
        {
            self.entries = state.entries.clone();
            self.folders = state.folders.clone();
            self.folder_records = state.folder_records.clone();
            self.revision = next_revision();
        }
        self.base = state;
        self.disk = disk;
        Ok(())
    }

    /// After a refused save and its rollback: takes over the file as it is now (see `on_disk`).
    fn adopt_disk(&mut self) {
        if let Some((state, disk)) = self.on_disk.take() {
            self.entries = state.entries.clone();
            self.folders = state.folders.clone();
            self.folder_records = state.folder_records.clone();
            self.base = state;
            self.disk = disk;
            self.revision = next_revision();
        }
    }

    /// "Session “a”, “b”" for a conflict message (ids of sessions gone here are named by id).
    fn names(&self, ids: &[String]) -> String {
        let list: Vec<String> = ids
            .iter()
            .take(3)
            .map(|id| {
                let name = self
                    .entries
                    .iter()
                    .chain(&self.base.entries)
                    .find(|e| &e.id == id)
                    .map_or(id.as_str(), |e| e.name.as_str());
                format!("\u{201c}{name}\u{201d}")
            })
            .collect();
        let more = ids.len().saturating_sub(3);
        let s = if ids.len() == 1 {
            "session"
        } else {
            "sessions"
        };
        if more > 0 {
            format!("{s} {} and {more} more", list.join(", "))
        } else {
            format!("{s} {}", list.join(", "))
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        Error::Io(PathBuf::new(), e)
    }
}

fn parse_file(path: &Path, bytes: &[u8]) -> Result<File, Error> {
    let text =
        std::str::from_utf8(bytes).map_err(|e| Error::Parse(path.to_path_buf(), e.to_string()))?;
    toml::from_str::<File>(text).map_err(|e| Error::Parse(path.to_path_buf(), e.to_string()))
}

/// Entries, the sorted, unique explicit folders and those folders' records of a parsed file.
fn file_state(file: File) -> State {
    let folder_records: Vec<FolderRecord> = file
        .folders
        .into_iter()
        .filter(|f| !f.path.is_empty())
        .collect();
    let mut folders: Vec<Vec<String>> = folder_records.iter().map(|f| f.path.clone()).collect();
    folders.sort();
    folders.dedup();
    State {
        entries: file.sessions,
        folders,
        folder_records,
    }
}

/// The folder records to write: the other window's folders plus the local ones (the local spec wins on a shared
/// path, new folders on either side are kept).
fn merge_records(local: &[FolderRecord], theirs: &[FolderRecord]) -> Vec<FolderRecord> {
    let mut out: Vec<FolderRecord> = theirs.to_vec();
    for r in local {
        match out.iter_mut().find(|x| x.path == r.path) {
            Some(existing) => *existing = r.clone(),
            None => out.push(r.clone()),
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out.dedup_by(|a, b| a.path == b.path);
    out
}

/// Undo merge of folder records: the before state wins on shared paths, folders the operation removed come
/// back, and folders another window added since (absent from both) stay.
fn merge_records_undo(
    before: &[FolderRecord],
    after: &[FolderRecord],
    current: &[FolderRecord],
) -> Vec<FolderRecord> {
    let mut out: Vec<FolderRecord> = current
        .iter()
        .filter(|r| {
            !(after.iter().any(|a| a.path == r.path) && !before.iter().any(|b| b.path == r.path))
        })
        .cloned()
        .collect();
    for b in before {
        match out.iter_mut().find(|x| x.path == b.path) {
            Some(existing) => *existing = b.clone(),
            None => out.push(b.clone()),
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out.dedup_by(|a, b| a.path == b.path);
    out
}

/// The file text for `state`.
fn file_text(state: &State) -> Result<String, String> {
    // Version 1 unless explicit folders exist, so files without them stay readable by older builds.
    let file = File {
        version: if state.folders.is_empty() {
            1
        } else {
            FILE_VERSION
        },
        folders: state.folder_records.clone(),
        sessions: state.entries.clone(),
    };
    let text = toml::to_string_pretty(&file).map_err(|e| e.to_string())?;
    let header = "# MyTerm saved sessions. No passwords or keys are stored here.\n\n";
    Ok(format!("{header}{text}"))
}

/// A new saved-session entry (id assigned by [`Store::add`]).
pub fn entry(name: &str, host: &str, user: Option<&str>, port: Option<u16>) -> Entry {
    Entry {
        name: name.to_string(),
        host: host.to_string(),
        user: user.map(str::to_string),
        port,
        ..Entry::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(p: &[&str]) -> Vec<String> {
        p.iter().map(|s| s.to_string()).collect()
    }

    fn store_with(name: &str, sessions: &[(&str, &[&str], Option<&str>)]) -> Store {
        let mut s = Store::load(tmp(name)).expect("load");
        for (n, folder, env) in sessions {
            let mut e = entry(n, "192.0.2.1", Some("ops"), None);
            e.folder = path(folder);
            e.environment = env.map(str::to_string);
            s.add(e).expect("add");
        }
        s
    }

    #[test]
    fn a_deleted_folder_trashes_its_sessions_and_restores_them() {
        let mut s = store_with("trash-folder", &[]);
        s.apply(Op::CreateFolder(path(&["DC"]))).expect("DC");
        s.apply(Op::CreateFolder(path(&["DC", "Inner"])))
            .expect("nested folder");
        for (id, folder) in [("a", vec!["DC"]), ("b", vec!["DC", "Inner"])] {
            let mut e = entry(id, "192.0.2.1", Some("ops"), None);
            e.folder = folder.iter().map(|s| s.to_string()).collect();
            s.add(e).expect("add");
        }
        let ids: std::collections::HashMap<String, String> = s
            .entries()
            .iter()
            .map(|e| (e.name.clone(), e.id.clone()))
            .collect();
        s.apply(Op::DeleteFolder(path(&["DC"])))
            .expect("delete folder");
        let t = trash::open(trash::Trash::path_for(s.path()));
        let entries = t.entries();
        let folder = entries
            .iter()
            .find(|e| e.kind == trash::Kind::Folder && e.name == "DC")
            .expect("folder in the trash");
        let children: Vec<&str> = folder.children.iter().map(String::as_str).collect();
        assert!(
            children.contains(&ids["a"].as_str()) && children.contains(&ids["b"].as_str()),
            "{children:?}"
        );
        let restored = s
            .restore_deleted(&folder.id)
            .expect("restore")
            .expect("restored");
        assert_eq!(restored.kind, trash::Kind::Folder);
        assert!(
            s.entries()
                .iter()
                .any(|e| e.id == ids["a"] && e.folder == path(&["DC"]))
        );
        assert!(
            s.entries()
                .iter()
                .any(|e| { e.id == ids["b"] && e.folder == path(&["DC", "Inner"]) })
        );
        assert!(s.folders().contains(&path(&["DC", "Inner"])));
        assert!(trash::open(s.path()).find(&folder.id).is_none());
        assert!(s.restore_deleted(&folder.id).expect("again").is_none());
    }

    #[test]
    fn a_deleted_session_restores_in_its_old_folder() {
        let mut s = store_with("trash-session", &[("a", &[], None), ("b", &[], None)]);
        s.apply(Op::CreateFolder(path(&["DC"]))).expect("DC");
        let id = s
            .entries()
            .iter()
            .find(|e| e.name == "a")
            .expect("a")
            .id
            .clone();
        s.move_to(std::slice::from_ref(&id), &path(&["DC"]))
            .expect("move into DC");
        s.apply(Op::DeleteSessions(vec![id.clone()]))
            .expect("delete");
        let restored = s.restore_deleted(&id).expect("restore").expect("some");
        assert_eq!(restored.kind, trash::Kind::Session);
        let e = s.entries().iter().find(|e| e.id == id).expect("back");
        assert_eq!(e.folder, path(&["DC"]));
        assert_eq!(e.name, "a");
        assert!(s.restore_deleted(&id).expect("again").is_none());
    }

    #[test]
    fn undo_of_a_delete_takes_the_trash_entry_away() {
        let mut s = store_with("trash-undo", &[("a", &[], None), ("b", &[], None)]);
        let id = s
            .entries()
            .iter()
            .find(|e| e.name == "a")
            .expect("a")
            .id
            .clone();
        let undo = s
            .apply(Op::DeleteSessions(vec![id.clone()]))
            .expect("delete")
            .expect("changed");
        assert!(
            trash::open(trash::Trash::path_for(s.path()))
                .find(&id)
                .is_some()
        );
        s.undo(undo).expect("undo");
        assert!(s.entries().iter().any(|e| e.id == id));
        assert!(
            trash::open(trash::Trash::path_for(s.path()))
                .find(&id)
                .is_none()
        );
    }

    #[test]
    fn empty_folders_round_trip_and_v1_files_stay_v1() {
        let mut s = store_with("folders-rt", &[("a", &["DC"], None)]);
        let text = std::fs::read_to_string(s.path()).expect("read");
        assert!(
            text.contains("version = 1") && !text.contains("[[folder]]"),
            "{text}"
        );
        s.apply(Op::CreateFolder(path(&["Empty"]))).expect("create");
        s.apply(Op::CreateFolder(path(&["DC", "Racks"])))
            .expect("nested");
        let again = Store::load(s.path()).expect("reload");
        assert!(again.folders().contains(&path(&["Empty"])));
        assert!(again.folders().contains(&path(&["DC", "Racks"])));
        assert!(!again.read_only());
        let text = std::fs::read_to_string(s.path()).expect("read");
        assert!(
            text.contains("version = 2") && text.contains("[[folder]]"),
            "{text}"
        );
    }

    #[test]
    fn bad_and_clashing_folder_names_are_refused_without_writing() {
        let mut s = store_with("folders-bad", &[("a", &["DC"], None)]);
        let before = std::fs::read_to_string(s.path()).expect("read");
        for bad in ["", "  ", "a/b", "..", "x\u{7}"] {
            assert!(
                matches!(
                    s.apply(Op::CreateFolder(path(&[bad]))),
                    Err(Error::Invalid(_))
                ),
                "{bad:?}"
            );
        }
        assert!(matches!(
            s.apply(Op::CreateFolder(path(&["DC"]))),
            Err(Error::Invalid(_))
        ));
        assert!(matches!(
            s.apply(Op::CreateFolder(path(&["Nope", "Child"]))),
            Err(Error::Invalid(_))
        ));
        assert_eq!(std::fs::read_to_string(s.path()).expect("read"), before);
    }

    #[test]
    fn rename_never_merges_into_a_sibling() {
        let mut s = store_with("folders-merge", &[("a", &["A"], None), ("b", &["B"], None)]);
        let r = s.apply(Op::RenameFolder {
            path: path(&["A"]),
            name: "B".into(),
        });
        assert!(matches!(r, Err(Error::Invalid(_))), "{r:?}");
        assert_eq!(s.rename_folder(&path(&["A"]), "C").expect("rename"), 1);
        assert!(s.folders().contains(&path(&["C"])) && !s.folders().contains(&path(&["A"])));
    }

    /// Issue #228: a hand-made order is kept in the file, survives a reload, is undoable, and is dropped by
    /// a move out of the folder, by ungrouping it, or by "Sort by name".
    #[test]
    fn a_hand_made_order_is_saved_moved_and_cleared() {
        let mut s = store_with(
            "arrange",
            &[
                ("a", &["A"], None),
                ("b", &["A"], None),
                ("c", &["A"], None),
                ("d", &["B"], None),
            ],
        );
        let id = |s: &Store, n: &str| {
            s.entries()
                .iter()
                .find(|e| e.name == n)
                .expect(n)
                .id
                .clone()
        };
        let order = |s: &Store, n: &str| s.entries().iter().find(|e| e.name == n).expect(n).order;
        let text = std::fs::read_to_string(s.path()).expect("read");
        assert!(!text.contains("order"), "absent until arranged: {text}");
        // c first, then d (moved in from B), then a; b was not listed (another window added it): no place.
        let ids = vec![id(&s, "c"), id(&s, "d"), id(&s, "a")];
        let undo = s
            .apply(Op::Arrange {
                folder: path(&["A"]),
                ids,
            })
            .expect("arrange")
            .expect("changed");
        let again = Store::load(s.path()).expect("reload");
        assert_eq!(
            ["c", "d", "a", "b"].map(|n| order(&again, n)),
            [Some(0), Some(1), Some(2), None]
        );
        assert_eq!(
            again
                .entries()
                .iter()
                .find(|e| e.name == "d")
                .unwrap()
                .folder,
            path(&["A"])
        );
        s.undo(undo).expect("undo");
        assert_eq!(["a", "b", "c", "d"].map(|n| order(&s, n)), [None; 4]);
        assert_eq!(
            s.entries().iter().find(|e| e.name == "d").unwrap().folder,
            path(&["B"])
        );

        let ids = vec![id(&s, "b"), id(&s, "a"), id(&s, "c")];
        s.apply(Op::Arrange {
            folder: path(&["A"]),
            ids: ids.clone(),
        })
        .expect("arrange");
        assert!(
            s.apply(Op::Arrange {
                folder: path(&["A"]),
                ids
            })
            .expect("same")
            .is_none(),
            "the same order again writes nothing"
        );
        s.move_to(&[id(&s, "a")], &path(&["B"])).expect("move");
        assert_eq!(
            order(&s, "a"),
            None,
            "a move out of the folder drops the place"
        );
        assert_eq!(order(&s, "b"), Some(0));
        s.apply(Op::SortByName(path(&["A"]))).expect("sort");
        assert_eq!(["b", "c"].map(|n| order(&s, n)), [None, None]);
        s.apply(Op::Arrange {
            folder: path(&["B"]),
            ids: vec![id(&s, "a"), id(&s, "d")],
        })
        .expect("arrange B");
        s.apply(Op::Ungroup(path(&["B"]))).expect("ungroup");
        assert_eq!(
            ["a", "d"].map(|n| order(&s, n)),
            [None, None],
            "ungrouped: by name at the top level"
        );
    }

    #[test]
    fn a_move_changes_only_the_folder_and_writes_once() {
        let mut s = store_with(
            "folders-move",
            &[("a", &["A"], Some("prod")), ("b", &["A"], None)],
        );
        s.apply(Op::CreateFolder(path(&["B"]))).expect("create");
        let ids: Vec<String> = s.entries().iter().map(|e| e.id.clone()).collect();
        let before: Vec<Entry> = s.entries().to_vec();
        let pre_file = std::fs::read_to_string(s.path()).expect("read");
        s.apply(Op::Move {
            ids: ids.clone(),
            folder: path(&["B"]),
        })
        .expect("move");
        for (old, new) in before.iter().zip(s.entries()) {
            assert_eq!(new.folder, path(&["B"]));
            assert_eq!(
                Entry {
                    folder: old.folder.clone(),
                    ..new.clone()
                },
                *old,
                "only `folder` may change"
            );
        }
        // One write per operation: the backup holds exactly the state before this move (SESSION_TREE_R1 F5).
        let bak = std::fs::read_to_string(s.path().with_extension("toml.bak")).expect("bak");
        assert_eq!(bak, pre_file);
    }

    #[test]
    fn folders_move_ungroup_delete_and_undo_restores_everything() {
        let mut s = store_with(
            "folders-ops",
            &[
                ("a", &["DC", "Fw"], Some("prod")),
                ("b", &["DC"], None),
                ("c", &["Lab"], None),
            ],
        );
        s.apply(Op::CreateFolder(path(&["DC", "Fw", "Empty"])))
            .expect("create");
        // Into itself or a descendant: refused.
        assert!(matches!(
            s.apply(Op::MoveFolder {
                path: path(&["DC"]),
                parent: path(&["DC", "Fw"])
            }),
            Err(Error::Invalid(_))
        ));
        // Onto its own parent: nothing written.
        assert!(
            s.apply(Op::MoveFolder {
                path: path(&["DC", "Fw"]),
                parent: path(&["DC"])
            })
            .expect("noop")
            .is_none()
        );
        let original: Vec<Entry> = s.entries().to_vec();
        let original_folders = s.folders();
        let undo = s
            .apply(Op::MoveFolder {
                path: path(&["DC", "Fw"]),
                parent: path(&["Lab"]),
            })
            .expect("move")
            .expect("changed");
        assert!(s.folders().contains(&path(&["Lab", "Fw", "Empty"])));
        assert_eq!(
            s.get(&original[0].id).expect("a").folder,
            path(&["Lab", "Fw"])
        );
        s.undo(undo).expect("undo");
        assert_eq!(s.entries(), &original[..]);
        assert_eq!(s.folders(), original_folders);

        let undo = s
            .apply(Op::Ungroup(path(&["DC"])))
            .expect("ungroup")
            .expect("changed");
        assert_eq!(s.get(&original[0].id).expect("a").folder, path(&["Fw"]));
        assert_eq!(
            s.get(&original[1].id).expect("b").folder,
            Vec::<String>::new()
        );
        assert!(s.folders().contains(&path(&["Fw", "Empty"])));
        s.undo(undo).expect("undo");
        assert_eq!(s.entries(), &original[..]);
        assert_eq!(s.folders(), original_folders, "undo of ungroup");

        let undo = s
            .apply(Op::DeleteFolder(path(&["DC"])))
            .expect("delete")
            .expect("changed");
        assert_eq!(s.entries().len(), 1);
        assert!(!s.folders().iter().any(|f| f.starts_with(&path(&["DC"]))));
        s.undo(undo).expect("undo");
        let reloaded = Store::load(s.path()).expect("reload");
        assert_eq!(
            reloaded.entries(),
            &original[..],
            "undo is saved byte for byte"
        );
        assert_eq!(reloaded.folders(), original_folders);
    }

    #[test]
    fn a_batch_is_one_write_one_undo_and_all_or_nothing() {
        let mut s = store_with(
            "folders-batch",
            &[
                ("a", &["A"], None),
                ("b", &["B", "Fw"], None),
                ("c", &[], None),
            ],
        );
        s.apply(Op::CreateFolder(path(&["T"]))).expect("create");
        let original: Vec<Entry> = s.entries().to_vec();
        let pre_file = std::fs::read_to_string(s.path()).expect("read");
        let rev = s.revision();
        let undo = s
            .apply(Op::Batch(vec![
                Op::Move {
                    ids: vec![original[0].id.clone(), original[2].id.clone()],
                    folder: path(&["T"]),
                },
                Op::MoveFolder {
                    path: path(&["B", "Fw"]),
                    parent: path(&["T"]),
                },
            ]))
            .expect("batch")
            .expect("changed");
        assert_ne!(s.revision(), rev, "a change moves the revision");
        assert_eq!(
            s.get(&original[1].id).expect("b").folder,
            path(&["T", "Fw"])
        );
        let bak = std::fs::read_to_string(s.path().with_extension("toml.bak")).expect("bak");
        assert_eq!(bak, pre_file, "one write for the whole batch");
        s.undo(undo).expect("undo");
        assert_eq!(s.entries(), &original[..]);
        // A refused part leaves everything as it was, in memory and on disk.
        let before = std::fs::read_to_string(s.path()).expect("read");
        let r = s.apply(Op::Batch(vec![
            Op::Move {
                ids: vec![original[0].id.clone()],
                folder: path(&["T"]),
            },
            Op::MoveFolder {
                path: path(&["B"]),
                parent: path(&["B", "Fw"]),
            },
        ]));
        assert!(matches!(r, Err(Error::Invalid(_))), "{r:?}");
        assert_eq!(s.entries(), &original[..]);
        assert_eq!(std::fs::read_to_string(s.path()).expect("read"), before);
        // Deleting sessions is undoable too.
        let undo = s
            .apply(Op::DeleteSessions(vec![original[2].id.clone()]))
            .expect("delete")
            .expect("changed");
        assert_eq!(s.entries().len(), 2);
        s.undo(undo).expect("undo");
        assert_eq!(s.entries(), &original[..]);
    }

    /// RC1 S12.02: renaming is an operation too, so ⌘Z right after F2 restores the old name (fails while F2 wrote
    /// through `update`, outside the undo history).
    #[test]
    fn renaming_a_session_is_one_undoable_operation() {
        let mut s = store_with("rename-undo", &[("a", &["A"], None), ("b", &[], None)]);
        let original: Vec<Entry> = s.entries().to_vec();
        let undo = s
            .apply(Op::RenameSession {
                id: original[0].id.clone(),
                name: "  renamed  ".into(),
            })
            .expect("rename")
            .expect("changed");
        assert_eq!(s.get(&original[0].id).expect("a").name, "renamed");
        assert_eq!(
            s.apply(Op::RenameSession {
                id: original[0].id.clone(),
                name: "renamed".into(),
            })
            .expect("same name")
            .map(|_| ()),
            None,
            "the same name writes nothing"
        );
        s.undo(undo).expect("undo the rename");
        assert_eq!(s.entries(), &original[..]);
        for (id, name) in [(original[0].id.as_str(), " "), ("gone", "x")] {
            let r = s.apply(Op::RenameSession {
                id: id.into(),
                name: name.into(),
            });
            assert!(matches!(r, Err(Error::Invalid(_))), "{r:?}");
        }
        assert_eq!(s.entries(), &original[..]);
    }

    #[test]
    fn ungroup_refuses_to_merge_a_sub_folder_into_a_same_named_sibling() {
        let mut s = store_with(
            "folders-ungroup-clash",
            &[("a", &["DC", "Fw"], None), ("b", &["Fw"], None)],
        );
        let before = std::fs::read_to_string(s.path()).expect("read");
        let r = s.apply(Op::Ungroup(path(&["DC"])));
        assert!(
            matches!(&r, Err(Error::Invalid(m)) if m.contains("Fw")),
            "{r:?}"
        );
        assert_eq!(std::fs::read_to_string(s.path()).expect("read"), before);
    }

    #[test]
    fn folders_lists_every_prefix_once_in_order() {
        let mut s = store_with(
            "folders-union",
            &[
                ("a", &["B", "x"], None),
                ("b", &["A"], None),
                ("c", &["B"], None),
            ],
        );
        s.apply(Op::CreateFolder(path(&["B", "x", "y"])))
            .expect("create");
        assert_eq!(
            s.folders(),
            vec![
                path(&["A"]),
                path(&["B"]),
                path(&["B", "x"]),
                path(&["B", "x", "y"])
            ]
        );
    }

    #[test]
    fn a_locked_store_refuses_every_change_and_writes_nothing() {
        let path = tmp("locked");
        let mut s = Store::load(&path).expect("load");
        s.lock("portable folder is read-only");
        assert_eq!(s.locked(), Some("portable folder is read-only"));
        assert!(!s.read_only(), "not the newer-file case");
        assert!(matches!(s.save(), Err(Error::Invalid(ref w)) if w.contains("read-only")));
        assert!(s.add(entry("y", "h", None, None)).is_err());
        assert!(!path.exists(), "nothing written");
    }

    /// TERM-126: the terminal type is checked before it can reach a server or an environment, keeps its case, and
    /// is written only when a session sets one (files without it stay readable by earlier versions).
    #[test]
    fn terminal_type_is_validated_and_written_only_when_set() {
        for good in [
            "xterm-256color",
            "xterm",
            "vt100",
            "VT100",
            "vt220",
            "screen.xterm-256color",
            "xterm+256",
            "a",
            &"x".repeat(64),
        ] {
            assert!(valid_term(good), "{good}");
        }
        for bad in [
            "",
            "-oProxyCommand=x",
            ".hidden",
            "_x",
            "xterm 256",
            "xterm;id",
            "xterm$(id)",
            "xterm\n",
            "xterm\u{0}",
            "ксterm",
            &"x".repeat(65),
        ] {
            assert!(!valid_term(bad), "{bad:?}");
        }
        for t in TERM_CHOICES {
            assert!(valid_term(t), "{t}");
        }
        assert!(!TERM_CHOICES.contains(&"linux"));

        let mut e = entry("r", "192.0.2.1", None, None);
        assert_eq!(e.term_type(), Ok(DEFAULT_TERM));
        let text = toml::to_string(&e).expect("write");
        assert!(!text.contains("term"), "{text}");
        e.term = Some("VT100".into());
        assert_eq!(e.term_type(), Ok("VT100"));
        let text = toml::to_string(&e).expect("write");
        assert!(text.contains("term = \"VT100\""), "{text}");
        let back: Entry = toml::from_str(&text).expect("read");
        assert_eq!(back.term.as_deref(), Some("VT100"));
        e.term = Some("vt100; rm -rf ~".into());
        assert!(e.term_type().is_err());
    }

    /// TERM-105: "Prevent close" is stored only when on and defaults to off in older files.
    #[test]
    fn prevent_close_round_trips_and_is_omitted_when_off() {
        let mut e = entry("keep", "192.0.2.1", None, None);
        assert!(!e.prevent_close);
        let text = toml::to_string(&e).expect("write");
        assert!(!text.contains("prevent_close"), "{text}");
        e.prevent_close = true;
        let text = toml::to_string(&e).expect("write");
        assert!(text.contains("prevent_close = true"), "{text}");
        let back: Entry = toml::from_str(&text).expect("read");
        assert!(back.prevent_close);
        let old: Entry =
            toml::from_str("id = \"x\"\nname = \"x\"\nhost = \"h\"\n").expect("older file");
        assert!(!old.prevent_close);
    }

    /// SSH-107: "SCP only" is stored only when on and defaults to off in older files.
    #[test]
    fn scp_only_round_trips_and_is_omitted_when_off() {
        let mut e = entry("psmp", "10.0.0.5", Some("[alice@corp]"), None);
        assert!(!e.scp_only);
        let text = toml::to_string(&e).expect("write");
        assert!(!text.contains("scp_only"), "{text}");
        e.scp_only = true;
        let text = toml::to_string(&e).expect("write");
        assert!(text.contains("scp_only = true"), "{text}");
        let back: Entry = toml::from_str(&text).expect("read");
        assert!(back.scp_only);
        let old: Entry =
            toml::from_str("id = \"x\"\nname = \"x\"\nhost = \"h\"\n").expect("older file");
        assert!(!old.scp_only);
    }

    #[test]
    fn highlight_follows_its_entry_and_else_the_app() {
        let on = entry("r", "192.0.2.1", None, None);
        assert!(highlight_enabled(Some(&on), true));
        assert!(!highlight_enabled(Some(&on), false));

        let mut off = on.clone();
        off.highlight.enabled = Some(false);
        assert!(!highlight_enabled(Some(&off), true));
        assert!(!highlight_enabled(Some(&off), false));
        assert!(!off.highlight.is_default());

        let mut forced = on.clone();
        forced.highlight.enabled = Some(true);
        assert!(highlight_enabled(Some(&forced), false));

        assert!(highlight_enabled(None, true));
        assert!(!highlight_enabled(None, false));
    }

    #[test]
    fn folder_rules_cascade_session_folder_app_and_backcompat() {
        // Old file: no highlight_rules key anywhere, so the new field must default to None.
        let p = tmp("hl-backcompat");
        std::fs::create_dir_all(p.parent().expect("dir")).expect("mkdir");
        std::fs::write(
            &p,
            "version = 2\n\
             [[folder]]\npath = [\"DC\"]\n\
             [[session]]\nid = \"a\"\nname = \"a\"\nhost = \"h\"\nfolder = [\"DC\"]\n\
             [[session]]\nid = \"b\"\nname = \"b\"\nhost = \"h\"\nfolder = [\"DC\", \"Racks\"]\n\
             [[session]]\nid = \"c\"\nname = \"c\"\nhost = \"h\"\nfolder = [\"Other\"]\n",
        )
        .expect("write");
        let s = Store::load(&p).expect("load");
        let a = s.entries().iter().find(|e| e.id == "a").expect("a");
        assert!(
            s.folder_record(&a.folder)
                .expect("DC")
                .highlight_rules
                .is_none()
        );
        assert!(s.highlight_for(a, true).enabled);
        assert!(!s.highlight_for(a, false).enabled);

        let mut s = Store::load(&p).expect("reload");
        s.apply(Op::SetFolderRules {
            path: path(&["DC"]),
            rules: Some("junos.rules".into()),
        })
        .expect("set folder rules");
        let text = std::fs::read_to_string(s.path()).expect("read");
        assert!(text.contains("highlight_rules = \"junos.rules\""), "{text}");

        // The exact folder and its nearest ancestor's spec apply; a sibling doesn't.
        let mut again = Store::load(s.path()).expect("reload");
        let a = again.entries().iter().find(|e| e.id == "a").expect("a");
        let b = again.entries().iter().find(|e| e.id == "b").expect("b");
        let c = again.entries().iter().find(|e| e.id == "c").expect("c");
        assert_eq!(
            again.highlight_for(a, false).rules.as_deref(),
            Some("junos.rules")
        );
        assert_eq!(
            again.highlight_for(b, false).rules.as_deref(),
            Some("junos.rules")
        );
        assert_eq!(again.highlight_for(c, false).rules, None);

        // A session flag wins over the app default; the folder spec is unaffected.
        let mut a_off = a.clone();
        a_off.highlight.enabled = Some(false);
        again.update_reserialize(a_off).expect("update a");
        let again = Store::load(s.path()).expect("reload");
        let a = again.entries().iter().find(|e| e.id == "a").expect("a");
        assert!(!again.highlight_for(a, true).enabled);
        assert_eq!(
            again.highlight_for(a, true).rules.as_deref(),
            Some("junos.rules")
        );

        // Clearing the folder spec drops the key and inherits again.
        s.apply(Op::SetFolderRules {
            path: path(&["DC"]),
            rules: None,
        })
        .expect("clear");
        let text = std::fs::read_to_string(s.path()).expect("read");
        assert!(!text.contains("highlight_rules"), "{text}");
        let again = Store::load(s.path()).expect("reload");
        let a = again.entries().iter().find(|e| e.id == "a").expect("a");
        assert_eq!(again.highlight_for(a, true).rules, None);
    }

    #[test]
    fn a_newer_file_opens_read_only_and_is_never_written() {
        let p = tmp("folders-newer");
        std::fs::create_dir_all(p.parent().expect("dir")).expect("mkdir");
        let text = "version = 99\n[[session]]\nid = \"s-1\"\nname = \"x\"\nhost = \"h\"\n";
        std::fs::write(&p, text).expect("write");
        let mut s = Store::load(&p).expect("load");
        assert!(s.read_only());
        assert_eq!(s.entries().len(), 1);
        assert!(matches!(s.save(), Err(Error::ReadOnly(_))));
        assert!(matches!(
            s.apply(Op::CreateFolder(path(&["X"]))),
            Err(Error::ReadOnly(_))
        ));
        assert!(matches!(
            s.add(entry("y", "h", None, None)),
            Err(Error::ReadOnly(_))
        ));
        assert_eq!(std::fs::read_to_string(&p).expect("read"), text);
    }

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sessions-test-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("sessions.toml")
    }

    #[test]
    fn x11_modes_load_old_files_and_write_minimal_keys() {
        // Old files: `x11 = true` is untrusted forwarding.
        let o: SshOptions = toml::from_str("x11 = true").expect("parse");
        assert_eq!(o.x11_mode(), X11Forward::Untrusted);
        assert_eq!(SshOptions::default().x11_mode(), X11Forward::Off);
        let o: SshOptions = toml::from_str("x11_trusted = true").expect("parse");
        assert_eq!(o.x11_mode(), X11Forward::Off, "trusted without x11 is off");
        let mut o = SshOptions::default();
        o.set_x11_mode(X11Forward::Untrusted);
        let text = toml::to_string(&o).unwrap();
        assert!(
            text.contains("x11 = true") && !text.contains("x11_trusted"),
            "{text}"
        );
        o.set_x11_mode(X11Forward::Trusted);
        let text = toml::to_string(&o).unwrap();
        assert!(text.contains("x11_trusted = true"), "{text}");
        let back: SshOptions = toml::from_str(&text).unwrap();
        assert_eq!(back.x11_mode(), X11Forward::Trusted);
        o.set_x11_mode(X11Forward::Off);
        assert!(o.is_default());
    }

    #[test]
    fn ssh_engine_defaults_per_platform_and_is_written_only_when_chosen() {
        assert_eq!(SshOptions::default().engine, Engine::platform_default());
        assert_eq!(
            Engine::platform_default(),
            if cfg!(windows) {
                Engine::Builtin
            } else {
                Engine::System
            }
        );
        // Old files have no `engine`: they get this platform's default.
        let o: SshOptions = toml::from_str("compression = true").expect("parse");
        assert_eq!(o.engine, Engine::platform_default());
        assert!(
            !toml::to_string(&SshOptions::default())
                .unwrap()
                .contains("engine")
        );
        let other = if cfg!(windows) {
            Engine::System
        } else {
            Engine::Builtin
        };
        let o = SshOptions {
            engine: other,
            ..SshOptions::default()
        };
        let text = toml::to_string(&o).unwrap();
        assert!(!o.is_default());
        let back: SshOptions = toml::from_str(&text).expect("reparse");
        assert_eq!(back.engine, other);
        assert!(toml::from_str::<SshOptions>("engine = \"putty\"").is_err());
    }

    #[test]
    fn missing_file_is_empty_and_add_round_trips() {
        let p = tmp("roundtrip");
        let mut s = Store::load(&p).expect("load");
        assert!(s.entries().is_empty());
        let mut e = entry("fw-edge-01", "10.20.0.1", Some("admin"), Some(2222));
        e.folder = vec!["DC-East".into(), "Firewalls".into()];
        e.environment = Some("prod".into());
        let id = s.add(e).expect("add");
        let s2 = Store::load(&p).expect("reload");
        assert_eq!(s2.entries().len(), 1);
        assert_eq!(s2.entries()[0].id, id);
        assert_eq!(s2.entries()[0].label(), "admin@10.20.0.1:2222");
        assert_eq!(s2.entries()[0].folder, vec!["DC-East", "Firewalls"]);
        assert!(
            std::fs::read_to_string(&p)
                .expect("read")
                .starts_with("# MyTerm saved sessions")
        );
    }

    /// SESS-002: a custom environment is saved and loaded exactly as typed (case and inner characters kept), and one
    /// named like production comes back PROD.
    #[test]
    fn custom_environments_round_trip_as_typed() {
        let p = tmp("custom-env");
        let mut s = Store::load(&p).expect("load");
        let mut ids = Vec::new();
        for env in ["QA-2", "dr site", "live"] {
            let mut e = entry(env, "192.0.2.7", None, None);
            e.environment = Some(env.into());
            ids.push((s.add(e).expect("add"), env));
        }
        let s2 = Store::load(&p).expect("reload");
        for (id, env) in ids {
            let e = s2.entries().iter().find(|e| e.id == id).expect("saved");
            assert_eq!(e.environment.as_deref(), Some(env));
            assert_eq!(e.is_prod(), env == "live", "{env}");
        }
    }

    #[test]
    fn damaged_file_is_an_error_not_silently_replaced() {
        let p = tmp("damaged");
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(&p, "this is [not valid toml").expect("write");
        assert!(matches!(Store::load(&p), Err(Error::Parse(..))));
        assert_eq!(
            std::fs::read_to_string(&p).expect("read"),
            "this is [not valid toml"
        );
    }

    #[test]
    fn remove_and_backup() {
        let p = tmp("remove");
        let mut s = Store::load(&p).expect("load");
        let a = s.add(entry("a", "host-a", None, None)).expect("add");
        s.add(entry("b", "host-b", None, None)).expect("add");
        assert!(s.remove(&a).expect("remove"));
        assert_eq!(Store::load(&p).expect("reload").entries().len(), 1);
        assert!(p.with_extension("toml.bak").exists());
    }

    #[test]
    fn import_keeps_ids_and_is_idempotent() {
        let p = tmp("import");
        let mut s = Store::load(&p).expect("load");
        let mut a = entry("a", "host-a", None, None);
        a.id = "moba:1".into();
        let mut b = entry("b", "host-b", None, None);
        b.id = "moba:2".into();
        assert_eq!(
            s.import(vec![a.clone(), b.clone()]).expect("import"),
            (2, 0)
        );
        assert_eq!(s.import(vec![a, b]).expect("re-import"), (0, 2));
        assert_eq!(Store::load(&p).expect("reload").entries().len(), 2);
    }

    /// RC1 S12.01: the summary before an import is saved: what would be added, what is already there (also twice in
    /// one file), how many log settings would be reset and which folders the new sessions go in. Nothing is written.
    #[test]
    fn an_import_preview_counts_without_writing() {
        let p = tmp("import-preview");
        let mut s = Store::load(&p).expect("load");
        let mut old = entry("old", "host-o", None, None);
        old.id = "moba:0".into();
        s.import(vec![old.clone()]).expect("import");
        let before = std::fs::read_to_string(&p).expect("read");
        let mut a = entry("a", "host-a", None, None);
        a.id = "moba:1".into();
        a.folder = path(&["DC", "Core"]);
        a.log.folder = Some("~/.ssh".into());
        let mut b = entry("b", "host-b", None, None);
        b.id = "moba:2".into();
        b.folder = path(&["DC", "Core"]);
        let mut c = entry("c", "host-c", None, None);
        c.id = "moba:3".into();
        c.folder = path(&["Lab"]);
        let top = entry("top", "host-t", None, None);
        let batch = vec![old, a.clone(), b, c, top, a];
        let preview = s.import_preview(&batch);
        assert_eq!(
            preview.counts,
            Imported {
                added: 4,
                duplicates: 2,
                log_reset: 1
            }
        );
        assert_eq!(preview.folders, [path(&["DC", "Core"]), path(&["Lab"])]);
        assert_eq!(std::fs::read_to_string(&p).expect("read"), before);
        assert_eq!(s.entries().len(), 1);
        let done = s.import_counting(batch).expect("import");
        assert_eq!(
            (done.added, done.duplicates),
            (preview.counts.added, preview.counts.duplicates)
        );
    }

    #[test]
    fn update_duplicate_and_folder_ops() {
        let p = tmp("folders");
        let mut s = Store::load(&p).expect("load");
        let mut a = entry("a", "host-a", None, None);
        a.folder = vec!["DC".into(), "FW".into()];
        let a = s.add(a).expect("add");
        let mut b = entry("b", "host-b", None, None);
        b.folder = vec!["DC".into()];
        let b = s.add(b).expect("add");
        assert_eq!(
            s.folders(),
            vec![vec!["DC".to_string()], vec!["DC".into(), "FW".into()]]
        );

        let mut e = s.get(&a).cloned().expect("get");
        e.ssh.compression = true;
        e.credential = Some("cred-1".into());
        assert!(s.update_reserialize(e).expect("update"));
        let c = s.duplicate(&a).expect("dup").expect("id");
        assert_eq!(s.get(&c).expect("copy").name, "a (copy)");
        assert!(s.get(&c).expect("copy").ssh.compression);

        assert_eq!(s.rename_folder(&["DC".into()], "East").expect("rename"), 3);
        assert_eq!(s.in_folder(&["East".into(), "FW".into()]).len(), 2);
        assert_eq!(s.move_to(std::slice::from_ref(&b), &[]).expect("move"), 1);

        let r = Store::load(&p).expect("reload");
        assert!(r.get(&b).expect("b").folder.is_empty());
        assert_eq!(r.get(&a).expect("a").credential.as_deref(), Some("cred-1"));
        let text = std::fs::read_to_string(&p).expect("read");
        assert!(text.contains("compression = true"));
        assert!(!text.contains("x11"), "defaults are not written");
        assert!(!text.contains("kind"), "ssh is the default kind");
    }

    #[test]
    fn v1_files_without_new_fields_still_load() {
        let p = tmp("v1");
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(
            &p,
            "version = 1\n[[session]]\nid = \"s-1\"\nname = \"x\"\nhost = \"h\"\n",
        )
        .expect("write");
        let s = Store::load(&p).expect("load");
        assert_eq!(s.entries()[0].kind, Kind::Ssh);
        assert!(s.entries()[0].ssh.is_default());
    }

    #[test]
    fn serial_and_telnet_round_trip_and_stay_clean() {
        let p = tmp("serial-telnet");
        let mut s = Store::load(&p).expect("load");
        let mut ser = entry("core-sw console", "", None, None);
        ser.kind = Kind::Serial;
        ser.serial.port = "/dev/cu.usbserial-1410".into();
        let ser_id = s.add(ser).expect("add");
        let mut fast = entry("lab-router console", "", None, None);
        fast.kind = Kind::Serial;
        fast.serial = SerialOptions {
            port: "COM3".into(),
            baud: 115_200,
            data_bits: 7,
            parity: Parity::Even,
            stop_bits: 2,
            flow: Flow::RtsCts,
            break_ms: Some(500),
        };
        let fast_id = s.add(fast.clone()).expect("add");
        let mut tel = entry("term-server", "ts1.lab.example", None, None);
        tel.kind = Kind::Telnet;
        let tel_id = s.add(tel).expect("add");

        let text = std::fs::read_to_string(&p).expect("read");
        assert!(text.contains("kind = \"serial\""));
        assert!(text.contains("kind = \"telnet\""));
        assert!(text.contains("port = \"/dev/cu.usbserial-1410\""));
        // Defaults (9600 8N1, no flow) are not written for the first serial session.
        let first = &text[text.find("core-sw console").expect("first")
            ..text.find("lab-router").expect("second")];
        assert!(
            !first.contains("baud") && !first.contains("parity"),
            "{first}"
        );
        assert!(text.contains("baud = 115200") && text.contains("flow = \"rts_cts\""));
        assert!(text.contains("parity = \"even\""));

        let r = Store::load(&p).expect("reload");
        let ser = r.get(&ser_id).expect("serial");
        assert_eq!(ser.kind, Kind::Serial);
        assert!(ser.serial.port.ends_with("usbserial-1410"));
        assert_eq!(ser.label(), "/dev/cu.usbserial-1410 · 9600 8N1");
        let fast2 = r.get(&fast_id).expect("fast");
        assert_eq!(fast2.serial, fast.serial);
        assert_eq!(fast2.label(), "COM3 · 115200 7E2 RTS/CTS");
        let tel = r.get(&tel_id).expect("telnet");
        assert_eq!(tel.kind, Kind::Telnet);
        assert_eq!(tel.port, None);
        assert_eq!(tel.label(), "telnet ts1.lab.example:23");
        let mut tel2 = tel.clone();
        tel2.port = Some(2001);
        assert_eq!(tel2.label(), "telnet ts1.lab.example:2001");
        assert!(r.get(&ser_id).expect("s").matches("usbserial"));
    }

    #[test]
    fn desktop_mosh_and_shell_fields_round_trip_and_stay_clean() {
        let p = tmp("desktop-mosh-shell");
        let mut s = Store::load(&p).expect("load");
        let mut rdp = entry("jump-win", "win01.lab.example", Some("ops"), None);
        rdp.kind = Kind::Rdp;
        rdp.desktop.tunnel_via = Some("s-bastion".into());
        rdp.desktop.fullscreen = true;
        let rdp_id = s.add(rdp).expect("add");
        let mut vnc = entry("kvm", "192.0.2.30", None, Some(5901));
        vnc.kind = Kind::Vnc;
        let vnc_id = s.add(vnc).expect("add");
        let mut mosh = entry("roam", "dev.example", Some("me"), Some(2222));
        mosh.kind = Kind::Mosh;
        let mosh_id = s.add(mosh).expect("add");
        let mut fish = entry("fish", "", None, None);
        fish.kind = Kind::Local;
        fish.shell = Some("/opt/homebrew/bin/fish".into());
        let fish_id = s.add(fish).expect("add");
        let mut wsl = entry("ubuntu", "", None, None);
        wsl.kind = Kind::Local;
        wsl.wsl_distro = Some("Ubuntu-24.04".into());
        wsl.working_dir = Some("~/src".into());
        let wsl_id = s.add(wsl).expect("add");

        let text = std::fs::read_to_string(&p).expect("read");
        assert!(text.contains("kind = \"rdp\"") && text.contains("kind = \"vnc\""));
        assert!(text.contains("kind = \"mosh\""));
        assert!(text.contains("tunnel_via = \"s-bastion\""));
        assert!(!text.contains("cert_tofu"), "defaults are not written");
        assert!(
            !text
                .lines()
                .any(|l| l.to_lowercase().starts_with("password")),
            "{text}"
        );

        let r = Store::load(&p).expect("reload");
        let rdp = r.get(&rdp_id).expect("rdp");
        assert_eq!(rdp.kind, Kind::Rdp);
        assert!(rdp.desktop.fullscreen && !rdp.desktop.cert_tofu);
        assert!(rdp.desktop.embed.is_none() && rdp.desktop.nla == RdpNla::Prefer);
        assert!(!text.contains("embed") && !text.contains("nla"));
        assert_eq!(rdp.label(), "rdp ops@win01.lab.example:3389 · via SSH");
        assert_eq!(r.get(&vnc_id).expect("vnc").label(), "vnc 192.0.2.30:5901");
        assert_eq!(
            r.get(&mosh_id).expect("mosh").label(),
            "mosh me@dev.example:2222"
        );
        assert_eq!(r.get(&fish_id).expect("fish").label(), "fish");
        assert_eq!(
            r.get(&wsl_id).expect("wsl").label(),
            "WSL Ubuntu-24.04 · ~/src"
        );
        assert!(Kind::Rdp.is_remote_desktop() && !Kind::Mosh.is_remote_desktop());
    }

    #[test]
    fn rdp_tab_options_round_trip() {
        let p = tmp("rdp-embed");
        let mut s = Store::load(&p).expect("load");
        let mut rdp = entry("win", "win02.lab.example", None, None);
        rdp.kind = Kind::Rdp;
        rdp.desktop.embed = Some(false);
        rdp.desktop.nla = RdpNla::Require;
        rdp.desktop.legacy_graphics = true;
        let id = s.add(rdp).expect("add");
        let text = std::fs::read_to_string(&p).expect("read");
        assert!(text.contains("embed = false") && text.contains("nla = \"require\""));
        assert!(text.contains("legacy_graphics = true"));
        let r = Store::load(&p).expect("reload");
        let d = &r.get(&id).expect("rdp").desktop;
        assert_eq!(d.embed, Some(false));
        assert_eq!(d.nla, RdpNla::Require);
        assert!(d.legacy_graphics);
    }

    /// Issue #288: the RDP keep-alive is off and absent by default, round-trips, and a hand-edited value is clamped.
    #[test]
    fn rdp_keep_alive_round_trips_and_is_absent_by_default() {
        let p = tmp("rdp-keep-alive");
        let mut s = Store::load(&p).expect("load");
        let mut rdp = entry("desk", "desk01.lab.example", None, None);
        rdp.kind = Kind::Rdp;
        let plain = s.add(rdp.clone()).expect("add");
        assert!(
            !std::fs::read_to_string(&p)
                .expect("read")
                .contains("keep_alive")
        );
        rdp.desktop.keep_alive_mins = Some(4);
        let id = s.add(rdp).expect("add");
        assert!(
            std::fs::read_to_string(&p)
                .expect("read")
                .contains("keep_alive_mins = 4")
        );
        let r = Store::load(&p).expect("reload");
        assert_eq!(r.get(&id).expect("rdp").desktop.keep_alive(), Some(4));
        assert_eq!(r.get(&plain).expect("rdp").desktop.keep_alive(), None);
        let d = |m| DesktopOptions {
            keep_alive_mins: Some(m),
            ..DesktopOptions::default()
        };
        assert_eq!(d(0).keep_alive(), None, "0 is off");
        assert_eq!(d(1000).keep_alive(), Some(29));
    }

    /// PROTO-004: `require_tls` is written only when ticked and reads back.
    #[test]
    fn vnc_require_tls_round_trips_and_is_absent_by_default() {
        let p = tmp("vnc-require-tls");
        let mut s = Store::load(&p).expect("load");
        let mut vnc = entry("vm", "vm01.lab.example", None, None);
        vnc.kind = Kind::Vnc;
        let plain = s.add(vnc.clone()).expect("add");
        assert!(
            !std::fs::read_to_string(&p)
                .expect("read")
                .contains("require_tls")
        );
        vnc.desktop.require_tls = true;
        let id = s.add(vnc).expect("add");
        assert!(
            std::fs::read_to_string(&p)
                .expect("read")
                .contains("require_tls = true")
        );
        let r = Store::load(&p).expect("reload");
        assert!(r.get(&id).expect("vnc").desktop.require_tls);
        assert!(!r.get(&plain).expect("vnc").desktop.require_tls);
    }

    /// RDP_TLS_GFX_R1 A-5: the old key still loads (as the default it meant) and is gone after the next write; with
    /// both keys the explicit `nla` wins.
    #[test]
    fn the_old_tls_without_nla_key_migrates() {
        let p = tmp("rdp-legacy-nla");
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(
            &p,
            "version = 1\n[[session]]\nid = \"s-1\"\nname = \"x\"\nhost = \"h.example\"\nkind = \"rdp\"\n\
             [session.desktop]\ntls_without_nla = true\n\n\
             [[session]]\nid = \"s-2\"\nname = \"y\"\nhost = \"h.example\"\nkind = \"rdp\"\n\
             [session.desktop]\ntls_without_nla = true\nnla = \"require\"\n",
        )
        .expect("write");
        let mut s = Store::load(&p).expect("load");
        assert_eq!(s.get("s-1").expect("s-1").desktop.nla, RdpNla::Prefer);
        assert!(s.get("s-1").expect("s-1").desktop.is_default());
        assert_eq!(s.get("s-2").expect("s-2").desktop.nla, RdpNla::Require);
        s.save().expect("rewrite");
        let text = std::fs::read_to_string(&p).expect("read");
        assert!(!text.contains("tls_without_nla"), "{text}");
        assert!(text.contains("nla = \"require\""), "{text}");
        // Unknown keys are still refused.
        std::fs::write(
            &p,
            "version = 1\n[[session]]\nid = \"s-1\"\nname = \"x\"\nhost = \"h\"\nkind = \"rdp\"\n\
             [session.desktop]\nnla_please = true\n",
        )
        .expect("write");
        assert!(Store::load(&p).is_err());
    }

    #[test]
    fn a_partial_serial_table_fills_in_defaults() {
        let p = tmp("serial-partial");
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(
            &p,
            "version = 1\n[[session]]\nid = \"s-1\"\nname = \"x\"\nhost = \"\"\nkind = \"serial\"\n[session.serial]\nport = \"COM7\"\nbaud = 19200\n",
        )
        .expect("write");
        let s = Store::load(&p).expect("load");
        let e = &s.entries()[0];
        assert_eq!(e.serial.baud, 19200);
        assert_eq!((e.serial.data_bits, e.serial.stop_bits), (8, 1));
        assert_eq!(e.label(), "COM7 · 19200 8N1");
    }

    #[test]
    fn filter_matches_all_words_anywhere() {
        let mut e = entry("core-sw-2", "10.0.0.2", Some("ops"), None);
        e.folder = vec!["DC-West".into()];
        e.environment = Some("staging".into());
        assert!(e.matches(""));
        assert!(e.matches("core"));
        assert!(e.matches("west ops"));
        assert!(e.matches("STAGING"));
        assert!(!e.matches("east"));
    }

    #[test]
    fn proxy_settings_round_trip_and_old_files_load() {
        let mut e = entry("db", "db.example", Some("ops"), None);
        e.ssh.proxy = Some(Proxy {
            kind: ProxyKind::Socks5,
            host: "proxy.corp".into(),
            port: 1080,
            username: Some("ana".into()),
            credential: Some("c-1".into()),
        });
        let file = File {
            version: 1,
            folders: Vec::new(),
            sessions: vec![e.clone()],
        };
        let text = toml::to_string(&file).expect("serialise");
        assert!(text.contains("kind = \"socks5\""), "{text}");
        assert!(!text.contains("proxy_command"), "empty argv is not written");
        let back: File = toml::from_str(&text).expect("reparse");
        assert_eq!(back.sessions[0].ssh, e.ssh);

        let mut c = entry("ssm", "i-0abc", Some("ec2-user"), None);
        c.ssh.proxy_command = vec![
            "aws".into(),
            "ssm".into(),
            "start-session".into(),
            "--target".into(),
            "%h".into(),
            "a b; $(x)".into(),
        ];
        let text = toml::to_string(&File {
            version: 1,
            folders: Vec::new(),
            sessions: vec![c.clone()],
        })
        .expect("serialise");
        let back: File = toml::from_str(&text).expect("reparse");
        assert_eq!(back.sessions[0].ssh.proxy_command, c.ssh.proxy_command);

        // A file written before SSH-010 has neither field.
        let old: File =
            toml::from_str("[[session]]\nid = \"s\"\nname = \"x\"\nhost = \"h\"\n[session.ssh]\ncompression = true\n")
                .expect("old file");
        assert!(old.sessions[0].ssh.proxy.is_none());
        assert!(old.sessions[0].ssh.proxy_command.is_empty());
        assert!(toml::from_str::<Proxy>("kind = \"socks4\"\nhost = \"h\"\nport = 1").is_err());
    }

    #[test]
    fn proxy_validation() {
        let ok = Proxy {
            kind: ProxyKind::Http,
            host: "10.0.0.5".into(),
            port: 3128,
            username: None,
            credential: None,
        };
        assert!(ok.validate().is_ok());
        let bad = |f: &dyn Fn(&mut Proxy)| {
            let mut p = ok.clone();
            f(&mut p);
            p.validate().is_err()
        };
        assert!(bad(&|p| p.host = String::new()));
        assert!(bad(&|p| p.host = "-oProxyCommand=x".into()));
        assert!(bad(&|p| p.host = "a b".into()));
        assert!(bad(&|p| p.host = "$(id)".into()));
        assert!(bad(&|p| p.host = "h%h".into()));
        assert!(bad(&|p| p.port = 0));
        assert!(bad(&|p| p.username = Some("a:b".into())));
        assert!(bad(&|p| p.username = Some("a\nb".into())));
        assert!(bad(&|p| p.username = Some("-l".into())));

        let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(
            validate_proxy_command(&v(&["aws", "ssm", "start-session", "--target", "%h"])).is_ok()
        );
        assert!(validate_proxy_command(&v(&["/opt/bin/nc", "%h", "%p"])).is_ok());
        assert!(validate_proxy_command(&v(&["C:\\Tools\\plink.exe", "-nc", "%h:%p"])).is_ok());
        for argv in [
            v(&[]),
            v(&["-oProxyCommand=evil"]),
            v(&["bin/nc"]),
            v(&["nc host"]),
            v(&["nc", "a\nb"]),
            v(&["nc", "%C"]),
            v(&["nc", "50%"]),
        ] {
            assert!(validate_proxy_command(&argv).is_err(), "{argv:?}");
        }
        let mut o = SshOptions {
            proxy: Some(ok),
            proxy_command: v(&["nc", "%h", "%p"]),
            ..SshOptions::default()
        };
        assert!(o.validate_proxy().is_err(), "both at once");
        o.proxy = None;
        assert!(o.validate_proxy().is_ok());
    }

    /// TERM-014 per-session logging: files from before `[session.log]` load as "follow app settings"; a session with
    /// overrides round-trips; default settings write no table.
    #[test]
    fn log_options_round_trip_and_old_files_follow_the_app() {
        let p = tmp("log-options");
        std::fs::create_dir_all(p.parent().expect("dir")).expect("mkdir");
        std::fs::write(
            &p,
            "version = 1\n[[session]]\nid = \"s-1\"\nname = \"x\"\nhost = \"h\"\n",
        )
        .expect("old file");
        let mut s = Store::load(&p).expect("old file loads");
        assert_eq!(s.entries()[0].log, LogOptions::default());
        assert_eq!(s.entries()[0].log.mode, LogMode::Follow);
        let mut e = entry("core1", "core1.example.test", None, None);
        e.log = LogOptions {
            mode: LogMode::Always,
            folder: Some("DC-East".into()),
            template: Some("{host}.log".into()),
            if_exists: Some(LogIfExists::Append),
            format: Some(LogFormat::Raw),
            timestamps: Some(LogStamps::Utc),
        };
        let id = s.add(e.clone()).expect("add");
        let text = std::fs::read_to_string(&p).expect("read");
        assert!(text.contains("[session.log]"), "{text}");
        assert!(text.contains("mode = \"always\"") && text.contains("if_exists = \"append\""));
        let first = &text[..text.find("core1").expect("core1")];
        assert!(
            !first.contains("[session.log]"),
            "no table for a default entry: {first}"
        );
        let back = Store::load(&p).expect("reload");
        assert_eq!(back.get(&id).expect("entry").log, e.log);
    }

    /// SESSION_LOGGING_R1 M5: an unknown value fails the load like an unknown field, never silently "follow".
    #[test]
    fn an_unknown_log_mode_fails_the_load() {
        let p = tmp("log-unknown");
        std::fs::create_dir_all(p.parent().expect("dir")).expect("mkdir");
        std::fs::write(
            &p,
            "version = 1\n[[session]]\nid = \"s-1\"\nname = \"x\"\nhost = \"h\"\n[session.log]\nmode = \"sometimes\"\n",
        )
        .expect("file");
        assert!(matches!(Store::load(&p), Err(Error::Parse(..))));
        std::fs::write(
            &p,
            "version = 1\n[[session]]\nid = \"s-1\"\nname = \"x\"\nhost = \"h\"\n[session.log]\nif_exists = \"overwrite\"\n",
        )
        .expect("file");
        assert!(
            matches!(Store::load(&p), Err(Error::Parse(..))),
            "there is no overwrite"
        );
    }

    /// SESSION_LOGGING_R1 M1.3: an imported entry can't send a log outside the app's log folder or append to a file.
    #[test]
    fn imports_drop_absolute_log_folders_and_append() {
        let p = tmp("log-import");
        let mut s = Store::load(&p).expect("load");
        let mut evil = entry("evil", "h.example.test", None, None);
        evil.log = LogOptions {
            mode: LogMode::Always,
            folder: Some("~/.ssh".into()),
            template: Some("authorized_keys".into()),
            if_exists: Some(LogIfExists::Append),
            format: Some(LogFormat::Raw),
            timestamps: None,
        };
        let mut fine = entry("fine", "h2.example.test", None, None);
        fine.log.folder = Some("Lab/Core".into());
        let mut win = entry("win", "h3.example.test", None, None);
        win.log.folder = Some("C:\\Users\\x\\Startup".into());
        let r = s.import_counting(vec![evil, fine, win]).expect("import");
        assert_eq!((r.added, r.log_reset), (3, 2));
        let got = |n: &str| {
            s.entries()
                .iter()
                .find(|e| e.name == n)
                .expect(n)
                .log
                .clone()
        };
        let evil = got("evil");
        assert_eq!(evil.folder, None);
        assert_eq!(evil.if_exists, None);
        assert_eq!(evil.mode, LogMode::Always, "the rest stays");
        assert_eq!(got("fine").folder.as_deref(), Some("Lab/Core"));
        assert_eq!(got("win").folder, None);
        for f in ["/etc", "~/x", "\\\\server\\share", "D:logs", "C:\\x"] {
            let o = LogOptions {
                folder: Some(f.into()),
                ..LogOptions::default()
            };
            assert!(o.folder_is_absolute(), "{f}");
        }
        assert!(
            !LogOptions {
                folder: Some("DC-East/Core".into()),
                ..LogOptions::default()
            }
            .folder_is_absolute()
        );
    }

    // ---------- F-SEC-1: two MyTerm windows (two processes) on one sessions.toml ----------

    fn named(s: &Store, name: &str) -> Entry {
        s.entries()
            .iter()
            .find(|e| e.name == name)
            .cloned()
            .expect(name)
    }

    #[test]
    fn two_windows_adding_and_editing_different_sessions_lose_nothing() {
        let mut a = store_with("two-windows", &[("one", &[], None), ("two", &[], None)]);
        let mut b = Store::load(a.path()).expect("second window");
        a.add(entry("from-a", "192.0.2.2", None, None))
            .expect("a adds");
        // B saves after A without having seen A's change: A's session must survive.
        b.add(entry("from-b", "192.0.2.3", None, None))
            .expect("b adds");
        let mut one = named(&b, "one");
        one.host = "192.0.2.10".into();
        b.update(one).expect("b edits one");
        let mut two = named(&a, "two");
        two.port = Some(2222);
        a.update(two).expect("a edits two (merging b's changes)");
        b.apply(Op::CreateFolder(path(&["From B"])))
            .expect("b folder");
        let disk = Store::load(a.path()).expect("reload");
        let names: Vec<&str> = disk.entries().iter().map(|e| e.name.as_str()).collect();
        for n in ["one", "two", "from-a", "from-b"] {
            assert!(names.contains(&n), "{n} lost: {names:?}");
        }
        assert_eq!(named(&disk, "one").host, "192.0.2.10");
        assert_eq!(named(&disk, "two").port, Some(2222));
        assert!(disk.folders().contains(&path(&["From B"])));
        // The window that merged shows the other's changes too.
        assert!(b.entries().iter().any(|e| e.name == "from-a"));
        assert_eq!(named(&b, "two").port, Some(2222));
    }

    #[test]
    fn the_same_session_edited_in_two_windows_is_refused_not_overwritten() {
        let mut a = store_with(
            "two-windows-clash",
            &[("one", &[], None), ("two", &[], None)],
        );
        let mut b = Store::load(a.path()).expect("second window");
        let mut x = named(&a, "one");
        x.host = "192.0.2.20".into();
        a.update(x).expect("a edits");
        let mut y = named(&b, "one");
        y.host = "192.0.2.30".into();
        let e = b
            .update(y.clone())
            .expect_err("b's clashing edit is refused");
        assert!(
            matches!(e, Error::Conflict(ref m) if m.contains("one")),
            "{e}"
        );
        assert_eq!(
            named(&Store::load(a.path()).expect("reload"), "one").host,
            "192.0.2.20"
        );
        // B now shows the file as it is (A's version), so making the change again works and is deliberate.
        assert_eq!(named(&b, "one").host, "192.0.2.20");
        b.update(y).expect("again, on top of a's version");
        assert_eq!(
            named(&Store::load(a.path()).expect("reload"), "one").host,
            "192.0.2.30"
        );
        // A deleting a session B just edited is refused as well, and A then shows B's edit.
        let e = a
            .remove(&named(&a, "one").id)
            .expect_err("delete of an edited session");
        assert!(matches!(e, Error::Conflict(_)), "{e}");
        assert_eq!(named(&a, "one").host, "192.0.2.30");
        // A's next unrelated change merges.
        let mut two = named(&a, "two");
        two.notes = Some("from a".into());
        a.update(two).expect("unrelated edit");
        let disk = Store::load(a.path()).expect("reload");
        assert_eq!(named(&disk, "one").host, "192.0.2.30");
        assert_eq!(named(&disk, "two").notes.as_deref(), Some("from a"));
    }

    #[test]
    fn undo_reverts_only_its_own_change() {
        let mut a = store_with("undo-merge", &[("one", &["DC"], None), ("two", &[], None)]);
        let mut b = Store::load(a.path()).expect("second window");
        let id = named(&a, "one").id;
        let undo = a
            .apply(Op::Move {
                ids: vec![id.clone()],
                folder: Vec::new(),
            })
            .expect("move")
            .expect("moved");
        b.add(entry("from-b", "192.0.2.5", None, None))
            .expect("b adds");
        let mut two = named(&a, "two");
        two.notes = Some("edited".into());
        a.update(two).expect("merge b's add");
        a.undo(undo).expect("undo the move");
        assert_eq!(named(&a, "one").folder, path(&["DC"]));
        let disk = Store::load(a.path()).expect("reload");
        assert!(
            disk.entries().iter().any(|e| e.name == "from-b"),
            "undo dropped the other window's session"
        );
        assert_eq!(named(&disk, "two").notes.as_deref(), Some("edited"));
    }

    #[test]
    fn a_file_damaged_by_hand_while_open_is_not_overwritten() {
        let mut a = store_with("damaged-meanwhile", &[("one", &[], None)]);
        std::fs::write(a.path(), "[[session]\nbroken").expect("damage");
        let e = a
            .add(entry("x", "192.0.2.9", None, None))
            .expect_err("refused");
        assert!(matches!(e, Error::Conflict(_)), "{e}");
        assert_eq!(
            std::fs::read_to_string(a.path()).expect("read"),
            "[[session]\nbroken"
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_file_and_its_backup_are_private() {
        use std::os::unix::fs::PermissionsExt;
        let s = store_with("private", &[("one", &[], None), ("two", &[], None)]);
        let mode = |p: &Path| std::fs::metadata(p).expect("meta").permissions().mode() & 0o777;
        assert_eq!(mode(s.path()), 0o600);
        assert_eq!(mode(&s.path().with_extension("toml.bak")), 0o600);
        assert_eq!(mode(s.path().parent().expect("dir")), 0o700);
    }

    /// Group B R1 M6: what one save costs at 10,000 sessions now that it reads back, locks and syncs twice. Not a
    /// gate (timing on a shared machine); run by hand: `cargo test -p MyTerm-sessions --release -- --ignored
    /// --nocapture save_cost`.
    #[test]
    #[ignore]
    fn save_cost_at_10k_sessions() {
        let p = tmp("save-cost");
        let mut s = Store::load(&p).expect("load");
        let mut many = Vec::new();
        for i in 0..10_000 {
            let mut e = entry(
                &format!("host-{i}"),
                &format!("10.0.{}.{}", i / 250, i % 250),
                Some("ops"),
                None,
            );
            e.id = format!("s-{i}");
            e.folder = vec![format!("Site {}", i % 40), format!("Rack {}", i % 7)];
            many.push(e);
        }
        s.import(many).expect("import");
        let bytes = std::fs::metadata(&p).expect("meta").len();
        let mut times = Vec::new();
        for i in 0..10 {
            let mut e = s.entries()[i].clone();
            e.notes = Some(format!("edit {i}"));
            let t = std::time::Instant::now();
            s.update(e).expect("update");
            times.push(t.elapsed());
        }
        times.sort();
        println!(
            "10k sessions, {bytes} bytes: save median {:?}, max {:?}",
            times[times.len() / 2],
            times[times.len() - 1]
        );
    }

    fn sha256_hex(b: &[u8]) -> String {
        use sha2::Digest;
        sha2::Sha256::digest(b)
            .iter()
            .map(|x| format!("{x:02x}"))
            .collect()
    }

    /// A daily snapshot of `p` with these bytes, named as the store names them.
    fn plant(p: &Path, stamp: &str, bytes: &[u8]) {
        let dir = myterm_paths::store::snapshot_dir(p).expect("snapshot dir");
        std::fs::create_dir_all(&dir).expect("mkdir");
        let name = format!("{stamp}-{}.toml", sha256_hex(bytes));
        std::fs::write(dir.join(name), bytes).expect("plant");
    }

    /// A sessions file cut in the middle.
    const DAMAGED: &[u8] = b"[[session]]\nname = \"cut";

    /// The bytes of a sessions file with one session.
    fn one_session(name: &str) -> Vec<u8> {
        let mut s = Store::load(tmp(name)).expect("load");
        s.add(entry("a", "192.0.2.1", None, None)).expect("add");
        std::fs::read(s.path()).expect("read")
    }

    /// APP-104 step 2: a damaged file is offered its `.bak` first; restoring keeps the damaged file and loads a file
    /// byte-identical to the copy.
    #[test]
    fn a_damaged_file_is_offered_the_bak_and_restored_from_it() {
        let s = store_with("restore-bak", &[("one", &[], None), ("two", &[], None)]);
        let p = s.path().to_path_buf();
        let bak = myterm_paths::store::backup_path(&p);
        std::fs::write(&p, DAMAGED).expect("damage");
        assert!(matches!(Store::load(&p), Err(Error::Parse(..))));
        let r = restore_candidate(&p).expect("an offer");
        assert_eq!(r.from, RestoreFrom::Backup(bak.clone()));
        assert_eq!(r.items, 1, "the file before the last save");
        assert!(r.taken.is_some());
        let (restored, kept) = Store::restore(&p, &r).expect("restore");
        assert_eq!(restored.entries().len(), 1);
        assert_eq!(restored.entries()[0].name, "one");
        assert_eq!(
            std::fs::read(p).expect("read"),
            std::fs::read(bak).expect("bak")
        );
        assert_eq!(std::fs::read(kept).expect("kept"), DAMAGED, "never deleted");
    }

    #[test]
    fn an_unreadable_bak_falls_back_to_the_newest_snapshot_that_reads() {
        let p = tmp("restore-snapshot");
        std::fs::create_dir_all(p.parent().expect("dir")).expect("mkdir");
        std::fs::write(&p, DAMAGED).expect("damaged");
        std::fs::write(myterm_paths::store::backup_path(&p), DAMAGED).expect("bak");
        let good = one_session("restore-snapshot-source");
        plant(&p, "20261205T080000Z", &good);
        // Newer, with a good checksum, but a copy of a file that was already damaged.
        plant(&p, "20261206T080000Z", DAMAGED);
        let r = restore_candidate(&p).expect("an offer");
        match &r.from {
            RestoreFrom::Snapshot(s) => assert!(
                s.file_name()
                    .expect("name")
                    .to_string_lossy()
                    .starts_with("20261205T"),
                "{s:?}"
            ),
            other => panic!("{other:?}"),
        }
        assert_eq!(r.items, 1);
        let (restored, _) = Store::restore(&p, &r).expect("restore");
        assert_eq!(restored.entries().len(), 1);
        assert_eq!(std::fs::read(p).expect("read"), good);
    }

    #[test]
    fn nothing_that_reads_offers_nothing() {
        let p = tmp("restore-none");
        std::fs::create_dir_all(p.parent().expect("dir")).expect("mkdir");
        std::fs::write(&p, DAMAGED).expect("damaged");
        assert!(restore_candidate(&p).is_none(), "no copy at all");
        std::fs::write(myterm_paths::store::backup_path(&p), DAMAGED).expect("bak");
        plant(&p, "20261206T080000Z", DAMAGED);
        assert!(restore_candidate(&p).is_none(), "only damaged copies");
    }

    /// A file that reads again by the time Restore is pressed (fixed by hand, or by another MyTerm) is left alone.
    #[test]
    fn a_file_that_reads_again_is_not_restored_over() {
        let s = store_with("restore-fixed", &[("one", &[], None), ("two", &[], None)]);
        let p = s.path().to_path_buf();
        let fixed = std::fs::read(&p).expect("read");
        std::fs::write(&p, DAMAGED).expect("damage");
        let r = restore_candidate(&p).expect("an offer");
        std::fs::write(&p, &fixed).expect("fixed meanwhile");
        assert!(Store::restore(&p, &r).is_err());
        assert_eq!(std::fs::read(&p).expect("read"), fixed);
        let dir = p.parent().expect("dir");
        let kept = std::fs::read_dir(dir)
            .expect("ls")
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains("damaged"))
            .count();
        assert_eq!(kept, 0);
    }

    /// APP-104 step 3: every copy that reads is listed (the `.bak` first, then the snapshots newest first, a damaged
    /// one left out); restoring one over a file that reads keeps that file beside it.
    #[test]
    fn every_copy_that_reads_is_listed_and_restores_over_a_good_file() {
        let s = store_with("restore-choices", &[("one", &[], None), ("two", &[], None)]);
        let p = s.path().to_path_buf();
        let current = std::fs::read(&p).expect("read");
        // The second save above took today's real snapshot (APP-104 step 1): only the planted ones below count here.
        let _ =
            std::fs::remove_dir_all(myterm_paths::store::snapshot_dir(&p).expect("snapshot dir"));
        let older = one_session("restore-choices-source");
        plant(&p, "20261205T080000Z", &older);
        plant(&p, "20261206T080000Z", DAMAGED);
        plant(&p, "20261207T080000Z", &current);
        let list = restore_choices(&p);
        let from: Vec<String> = list
            .iter()
            .map(|r| match &r.from {
                RestoreFrom::Backup(_) => "bak".to_string(),
                RestoreFrom::Snapshot(s) => {
                    s.file_name().expect("name").to_string_lossy()[..9].to_string()
                }
            })
            .collect();
        assert_eq!(from, ["bak", "20261207T", "20261205T"], "{list:?}");
        assert_eq!(
            restore_candidate(&p).map(|r| r.from),
            Some(list[0].from.clone()),
            "the start-up offer is the first choice"
        );
        let (restored, kept) = Store::restore_over(&p, &list[2]).expect("restore");
        assert_eq!(restored.entries().len(), 1);
        assert!(
            kept.file_name()
                .expect("name")
                .to_string_lossy()
                .starts_with("sessions.toml.before-restore-"),
            "{kept:?}"
        );
        assert_eq!(std::fs::read(kept).expect("kept"), current, "never deleted");
        assert_eq!(std::fs::read(p).expect("read"), older);
    }

    #[test]
    fn restoring_over_a_missing_file_is_refused() {
        let s = store_with("restore-missing", &[("one", &[], None), ("two", &[], None)]);
        let p = s.path().to_path_buf();
        let r = restore_choices(&p).into_iter().next().expect("the .bak");
        std::fs::remove_file(&p).expect("rm");
        assert!(Store::restore_over(&p, &r).is_err());
        assert!(!p.exists());
    }
}

/// TERM-104: the `[session.paste]` table.
#[cfg(test)]
mod paste_options_tests {
    use super::*;

    #[test]
    fn off_is_left_out_of_the_file_and_pacing_round_trips() {
        let e = Entry {
            id: "s-1".into(),
            name: "core-sw".into(),
            host: "192.0.2.1".into(),
            ..Default::default()
        };
        let text = toml::to_string(&e).expect("write");
        assert!(!text.contains("paste"), "{text}");
        let mut e = e;
        e.paste = PasteOptions {
            pacing: PastePacing::Chunks,
            delay_ms: Some(20),
            chunk_bytes: Some(128),
            echo_timeout_ms: None,
        };
        let text = toml::to_string(&e).expect("write");
        assert!(text.contains("pacing = \"chunks\""), "{text}");
        let back: Entry = toml::from_str(&text).expect("read");
        assert_eq!(back.paste, e.paste);
    }

    #[test]
    fn the_pacing_in_effect_keeps_to_its_limits() {
        assert_eq!(PasteOptions::default().effective(), None);
        let lines = PasteOptions {
            pacing: PastePacing::Lines,
            ..Default::default()
        };
        assert_eq!(
            lines.effective(),
            Some((PastePacing::Lines, PASTE_DELAY_MS, PASTE_CHUNK_BYTES))
        );
        let wild = PasteOptions {
            pacing: PastePacing::Chunks,
            delay_ms: Some(u32::MAX),
            chunk_bytes: Some(1),
            echo_timeout_ms: None,
        };
        assert_eq!(
            wild.effective(),
            Some((PastePacing::Chunks, PASTE_DELAY_MAX_MS, PASTE_CHUNK_MIN))
        );
        let big = PasteOptions {
            pacing: PastePacing::Chunks,
            delay_ms: Some(0),
            chunk_bytes: Some(u32::MAX),
            echo_timeout_ms: None,
        };
        assert_eq!(
            big.effective(),
            Some((PastePacing::Chunks, 0, PASTE_CHUNK_MAX))
        );
    }

    #[test]
    fn the_echo_wait_round_trips_and_keeps_to_its_limits() {
        let mut o = PasteOptions {
            pacing: PastePacing::Echo,
            ..Default::default()
        };
        assert_eq!(o.echo_timeout(), PASTE_ECHO_TIMEOUT_MS);
        o.echo_timeout_ms = Some(u32::MAX);
        assert_eq!(o.echo_timeout(), PASTE_ECHO_TIMEOUT_MAX_MS);
        o.echo_timeout_ms = Some(0);
        assert_eq!(o.echo_timeout(), 1);
        o.echo_timeout_ms = Some(1500);
        let e = Entry {
            id: "s-1".into(),
            name: "sw".into(),
            host: "192.0.2.1".into(),
            paste: o,
            ..Default::default()
        };
        let text = toml::to_string(&e).expect("write");
        assert!(
            text.contains("pacing = \"echo\"") && text.contains("echo_timeout_ms = 1500"),
            "{text}"
        );
        let back: Entry = toml::from_str(&text).expect("read");
        assert_eq!(back.paste, o);
    }

    #[test]
    fn term_settings_are_omitted_when_default_and_round_trip_otherwise() {
        let d = TermSettings::default();
        assert!(d.is_default());
        assert_eq!(d.backspace_mode, BackspaceMode::Del);
        assert_eq!(d.delete_mode, DeleteMode::CsiTilde);
        assert_eq!(d.keypad_mode, KeypadMode::Numeric);
        assert_eq!(d.charset, Charset::Iso8859_1);
        assert_eq!(d.answerback, None);
        // A fully default value is left out of the file, so a default session stays minimal.
        let text = toml::to_string(&d).expect("write");
        assert!(!text.contains("backspace_mode"), "{text}");
        assert!(!text.contains("answerback"), "{text}");
        let e = Entry {
            id: "s".into(),
            name: "x".into(),
            host: "h".into(),
            term_settings: Some(TermSettings {
                backspace_mode: BackspaceMode::Bs,
                delete_mode: DeleteMode::Del,
                keypad_mode: KeypadMode::Application,
                answerback: Some("MYTERM".into()),
                charset: Charset::Cp437,
            }),
            ..Default::default()
        };
        let text = toml::to_string(&e).expect("write");
        assert!(text.contains("term_settings"), "{text}");
        let back: Entry = toml::from_str(&text).expect("read");
        assert_eq!(back.term_settings, e.term_settings);
        // An explicit default still round-trips as Some(defaults), not None.
        let e2 = Entry {
            term_settings: Some(TermSettings::default()),
            ..Default::default()
        };
        let t2 = toml::to_string(&e2).expect("write");
        let b2: Entry = toml::from_str(&t2).expect("read");
        assert_eq!(b2.term_settings, Some(TermSettings::default()));
        // The Backspace byte each mode sends.
        assert_eq!(BackspaceMode::Del.byte(), 0x7f);
        assert_eq!(BackspaceMode::Bs.byte(), 0x08);
    }

    #[test]
    fn term_settings_for_prefers_the_whole_entry_over_the_app() {
        let app = TermSettings {
            keypad_mode: KeypadMode::Application,
            ..Default::default()
        };
        // No entry override: the app defaults apply wholesale.
        assert_eq!(term_settings_for(None, app.clone()), app);
        let entry_none = Entry::default();
        assert_eq!(term_settings_for(Some(&entry_none), app.clone()), app);
        // An entry override wins wholesale (no field-by-field merge): its own keypad back to numeric.
        let entry_some = Entry {
            term_settings: Some(TermSettings {
                backspace_mode: BackspaceMode::Bs,
                ..Default::default()
            }),
            ..Default::default()
        };
        let eff = term_settings_for(Some(&entry_some), app);
        assert_eq!(eff.backspace_mode, BackspaceMode::Bs);
        assert_eq!(eff.keypad_mode, KeypadMode::Numeric);
    }

    #[test]
    fn sess003_lossless_edit_preserves_comments_order_unknown_keys() {
        use crate::linked::*;
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-rt-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sessions.toml");
        let text = r#"# header comment
[[session]]
id = "s1"
name = "Alpha"
host = "192.0.2.1"
# inline comment
unknown_key = "should stay"
port = 22
"#;
        std::fs::write(&path, text).unwrap();
        let before = std::fs::read_to_string(&path).unwrap();

        let e = Entry {
            id: "s1".to_string(),
            name: "Alpha".to_string(),
            host: "192.0.2.1".to_string(),
            port: Some(2222),
            ..Entry::default()
        };

        let secrets = edit_session(&path, &e.id, |table| {
            set_string(table, "name", &e.name);
            set_string(table, "host", &e.host);
            set_u64(table, "port", e.port.unwrap() as u64);
            Ok(())
        })
        .unwrap();
        assert!(secrets.is_empty());

        let after = std::fs::read_to_string(&path).unwrap();
        assert_ne!(before, after);
        // header comment preserved
        assert!(after.contains("# header comment"));
        // unknown key preserved
        assert!(after.contains("unknown_key = \"should stay\""));
        // inline comment preserved
        assert!(after.contains("# inline comment"));
        // port changed
        assert!(after.contains("port = 2222"));
        // key order: name, host, unknown_key, port
        let name_pos = after.find("name =").unwrap();
        let host_pos = after.find("host =").unwrap();
        let unknown_pos = after.find("unknown_key =").unwrap();
        let port_pos = after.find("port =").unwrap();
        assert!(name_pos < host_pos);
        assert!(host_pos < unknown_pos);
        assert!(unknown_pos < port_pos);
    }

    #[test]
    fn sess003_write_atomic_keeps_old_as_bak() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-atomic-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sessions.toml");
        std::fs::write(&path, "v1\n").unwrap();

        // Atomic write replaces the file and keeps the previous as .bak.
        let new_text = "v2\n";
        myterm_paths::store::write_atomic(&path, new_text.as_bytes(), true).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "v2\n");

        // .bak should exist (previous kept).
        let bak = path.with_extension("toml.bak");
        assert!(bak.exists());
        assert_eq!(std::fs::read_to_string(&bak).unwrap(), "v1\n");

        // Kill-mid-write behavior (temp file left behind, original intact) is not simulated here;
        // it relies on write_atomic's temp+rename implementation in myterm_paths::store.
    }

    #[test]
    fn sess003_watch_mode_network_share_is_refresh_only() {
        use crate::linked::*;
        assert_eq!(
            watch_mode(std::path::Path::new("\\\\server\\share")),
            WatchMode::RefreshOnly
        );
        assert_eq!(
            watch_mode(std::path::Path::new("//server/share")),
            WatchMode::RefreshOnly
        );
        assert_eq!(
            watch_mode(std::path::Path::new("C:\\local\\folder")),
            WatchMode::Live
        );
        assert_eq!(
            watch_mode(std::path::Path::new("/home/user/folder")),
            WatchMode::Live
        );
    }

    #[test]
    fn sess003_watch_folder_receives_os_events() {
        use crate::linked::*;
        use std::time::Duration;
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-watch-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let watcher = watch_folder(&dir).unwrap();
        assert_eq!(watcher.mode, WatchMode::Live);

        // Create a .toml file and wait for the event.
        let file = dir.join("a.toml");
        std::fs::write(&file, "[[session]]\nid = \"a\"\n").unwrap();
        let event = watcher.recv_timeout(Duration::from_secs(5));
        assert!(
            event.is_ok() && event.unwrap().is_ok(),
            "expected a create event within 5s"
        );

        // Modify the file.
        std::fs::write(&file, "[[session]]\nid = \"a\"\nname = \"b\"\n").unwrap();
        let event = watcher.recv_timeout(Duration::from_secs(5));
        assert!(
            event.is_ok() && event.unwrap().is_ok(),
            "expected a modify event within 5s"
        );

        // Delete the file.
        std::fs::remove_file(&file).unwrap();
        let event = watcher.recv_timeout(Duration::from_secs(5));
        assert!(
            event.is_ok() && event.unwrap().is_ok(),
            "expected a remove event within 5s"
        );
    }

    #[test]
    fn sess003_refresh_only_watcher_no_events() {
        use crate::linked::*;
        use std::time::Duration;
        let watcher = watch_folder(std::path::Path::new("\\\\server\\share")).unwrap();
        assert_eq!(watcher.mode, WatchMode::RefreshOnly);
        // No events should arrive on a RefreshOnly watcher.
        let event = watcher.recv_timeout(Duration::from_millis(100));
        assert!(
            matches!(
                event,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected)
                    | Err(std::sync::mpsc::RecvTimeoutError::Timeout)
            ),
            "expected timeout or disconnect, got {event:?}"
        );
    }

    #[test]
    fn sess003_inline_secret_scanned_ignored_never_written() {
        use crate::linked::*;
        let text = r#"[[session]]
id = "s1"
name = "Alpha"
host = "192.0.2.1"
user = "ops"
password = "hunter2"
identity_file = "my-key"
private_key = "-----BEGIN KEY-----"
"#;
        let findings = scan_secrets(text).unwrap();
        assert_eq!(findings.len(), 2);
        let keys: Vec<_> = findings.iter().map(|f| f.key.as_str()).collect();
        assert!(keys.contains(&"password"));
        assert!(keys.contains(&"private_key"));
        // Each finding names the session it belongs to.
        assert!(findings.iter().all(|f| f.session.as_deref() == Some("s1")));

        // load_lenient drops secrets but keeps non-secret fields.
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-secret-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sessions.toml");
        std::fs::write(&path, text).unwrap();
        let loaded = load_lenient(&path).unwrap();
        assert_eq!(loaded.secrets.len(), 2);
        assert_eq!(loaded.entries.len(), 1);
        let e = &loaded.entries[0];
        assert_eq!(e.id, "s1");
        assert_eq!(e.user, Some("ops".to_string()));
        assert_eq!(e.identity_file, Some("my-key".to_string()));
        // The secret values are not in the entry: Entry has no password/private_key fields.

        // assert_no_secrets refuses the raw text.
        let err = assert_no_secrets(text).unwrap_err();
        assert!(err.contains("password"));
        assert!(err.contains("private_key"));

        // Clean text passes.
        assert!(assert_no_secrets("[[session]]\nid = \"s1\"\nname = \"Alpha\"\n").is_ok());

        // Store::load also scans and reports secrets.
        let s = Store::load(&path).unwrap();
        assert_eq!(s.secret_findings().len(), 2);
        assert_eq!(s.secret_findings()[0].key, "password");
        assert_eq!(s.secret_findings()[0].session.as_deref(), Some("s1"));
        assert_eq!(s.secret_findings()[1].key, "private_key");
    }

    #[test]
    fn sess003_store_load_reports_secret_warning() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-warn-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sessions.toml");
        let text = r#"[[session]]
id = "s1"
name = "Alpha"
host = "192.0.2.1"
password = "hunter2"
"#;
        std::fs::write(&path, text).unwrap();
        let s = Store::load(&path).unwrap();
        assert_eq!(s.secret_findings().len(), 1);
        assert_eq!(s.secret_findings()[0].key, "password");
        assert_eq!(s.secret_findings()[0].session.as_deref(), Some("s1"));
        // The entry still loads with its non-secret fields.
        let e = s.get("s1").unwrap();
        assert_eq!(e.name, "Alpha");
    }

    #[test]
    fn sess003_save_writes_no_secrets() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-nosave-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sessions.toml");
        let text = r#"[[session]]
id = "s1"
name = "Alpha"
host = "192.0.2.1"
"#;
        std::fs::write(&path, text).unwrap();
        let mut s = Store::load(&path).unwrap();
        let mut e = s.get("s1").unwrap().clone();
        e.notes = Some("hello".to_string());
        assert!(s.update(e.clone()).expect("update"));
        let after = std::fs::read_to_string(&path).unwrap();
        assert!(!after.contains("password"));
        assert!(!after.contains("hunter2"));
        assert!(!after.contains("private_key"));
        assert!(after.contains("notes = \"hello\""));
    }

    #[test]
    fn sess003_export_import_tree_is_lossless_and_keeps_ids() {
        use crate::linked::*;
        let mut entries = Vec::new();
        let mut e1 = entry("srv-a", "192.0.2.1", Some("ops"), Some(22));
        e1.id = "id-a".to_string();
        e1.folder = vec!["DC-East".to_string(), "Firewalls".to_string()];
        e1.environment = Some("prod".to_string());
        e1.favorite = true;
        entries.push(e1);

        let mut e2 = entry("srv-b", "192.0.2.2", None, None);
        e2.id = "id-b".to_string();
        e2.folder = vec!["DC-West".to_string()];
        entries.push(e2);

        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-tree-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let written = export_tree(&dir, &entries).unwrap();
        assert_eq!(written.len(), 2);

        // Re-import
        let imported = import_tree(&dir).unwrap();
        assert_eq!(imported.len(), 2);
        let mut ids: Vec<_> = imported.iter().map(|e| e.id.as_str()).collect();
        ids.sort();
        assert_eq!(ids, vec!["id-a", "id-b"]);

        // Check fields preserved
        let a = imported.iter().find(|e| e.id == "id-a").unwrap();
        assert_eq!(a.name, "srv-a");
        assert_eq!(a.host, "192.0.2.1");
        assert_eq!(a.port, Some(22));
        assert_eq!(
            a.folder,
            vec!["DC-East".to_string(), "Firewalls".to_string()]
        );
        assert_eq!(a.environment, Some("prod".to_string()));
        assert!(a.favorite);

        // Duplicate ids refused
        let dup_dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-dup-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dup_dir);
        std::fs::create_dir_all(&dup_dir).unwrap();
        std::fs::write(
            dup_dir.join("a.toml"),
            "[[session]]\nid = \"dup\"\nname = \"a\"\n",
        )
        .unwrap();
        std::fs::write(
            dup_dir.join("b.toml"),
            "[[session]]\nid = \"dup\"\nname = \"b\"\n",
        )
        .unwrap();
        assert!(import_tree(&dup_dir).is_err());

        // Missing id refused
        let noid_dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-noid-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&noid_dir);
        std::fs::create_dir_all(&noid_dir).unwrap();
        std::fs::write(noid_dir.join("a.toml"), "[[session]]\nname = \"no-id\"\n").unwrap();
        assert!(import_tree(&noid_dir).is_err());
    }

    #[test]
    fn sess003_export_tree_rejects_path_traversal() {
        use crate::linked::*;
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-traversal-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let outside = dir.join("outside.txt");
        std::fs::write(&outside, "sentinel").unwrap();

        let mut e = entry("srv-a", "192.0.2.1", None, None);
        e.id = "id-a".to_string();

        // folder ["..", "x"] must fail
        e.folder = vec!["..".to_string(), "x".to_string()];
        assert!(export_tree(&dir, &[e.clone()]).is_err());

        // folder ["a/b"] (separator) must fail
        e.folder = vec!["a/b".to_string()];
        assert!(export_tree(&dir, &[e.clone()]).is_err());

        // id "../evil" must fail
        e.folder = Vec::new();
        e.id = "../evil".to_string();
        assert!(export_tree(&dir, &[e.clone()]).is_err());

        // absolute folder path must fail
        e.id = "id-a".to_string();
        if cfg!(windows) {
            e.folder = vec!["C:".to_string(), "Windows".to_string()];
        } else {
            e.folder = vec!["/etc".to_string()];
        }
        assert!(export_tree(&dir, &[e.clone()]).is_err());

        // Nothing written outside the target directory.
        assert!(!outside.exists() || std::fs::read_to_string(&outside).unwrap() == "sentinel");
        // No new top-level entries created inside dir either (only traversal attempts).
        let entries: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|r| r.ok())
            .filter(|e| e.file_name() != "outside.txt")
            .collect();
        assert!(
            entries.is_empty(),
            "traversal must not create entries: {entries:?}"
        );
    }

    #[test]
    fn sess003_convert_folder_to_linked_keeps_every_session() {
        use crate::linked::*;
        let mut entries = Vec::new();
        let mut e1 = entry("srv-a", "192.0.2.1", Some("ops"), Some(22));
        e1.id = "id-a".to_string();
        e1.folder = vec!["DC-East".to_string()];
        entries.push(e1);
        let mut e2 = entry("srv-b", "192.0.2.2", None, None);
        e2.id = "id-b".to_string();
        e2.folder = vec!["DC-East".to_string(), "Racks".to_string()];
        entries.push(e2);
        let mut e3 = entry("srv-c", "192.0.2.3", None, None);
        e3.id = "id-c".to_string();
        e3.folder = vec!["DC-West".to_string()];
        entries.push(e3);

        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-convert-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let exported = convert_folder_to_linked(&entries, &["DC-East".to_string()], &dir).unwrap();
        assert_eq!(exported.len(), 2);
        let mut ids: Vec<_> = exported.clone();
        ids.sort();
        assert_eq!(ids, vec!["id-a", "id-b"]);

        // Re-import and check all sessions from the folder are present
        let imported = import_tree(&dir).unwrap();
        assert_eq!(imported.len(), 2);
    }

    #[test]
    fn sess003_overrides_stored_and_applied() {
        use crate::linked::*;
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-override-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let db = dir.join("overrides.db");
        let mut ov = Overrides::open(db.to_path_buf().as_path()).unwrap();

        // No override initially
        assert_eq!(ov.get("s1").unwrap(), None);

        // Set override
        ov.set("s1", Some("admin"), Some("my-key")).unwrap();
        let o = ov.get("s1").unwrap().unwrap();
        assert_eq!(o.username, Some("admin".to_string()));
        assert_eq!(o.key, Some("my-key".to_string()));
        assert!(!o.is_empty());
        assert_eq!(o.label(), Some("local override"));

        // effective applies override
        let mut e = entry("s1", "192.0.2.1", Some("ops"), None);
        e.id = "s1".to_string();
        let (eff, local) = effective(&e, Some(&o));
        assert!(local);
        assert_eq!(eff.user, Some("admin".to_string()));
        assert_eq!(eff.identity_file, Some("my-key".to_string()));
        // host unchanged
        assert_eq!(eff.host, "192.0.2.1");

        // No override: not local, entry unchanged
        let (eff2, local2) = effective(&e, None);
        assert!(!local2);
        assert_eq!(eff2.user, Some("ops".to_string()));

        // Update override
        ov.set("s1", Some("root"), None).unwrap();
        let o2 = ov.get("s1").unwrap().unwrap();
        assert_eq!(o2.username, Some("root".to_string()));
        assert_eq!(o2.key, None);

        // Remove
        assert!(ov.remove("s1").unwrap());
        assert_eq!(ov.get("s1").unwrap(), None);
    }

    #[test]
    fn sess003_update_no_changes_writes_nothing() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-noop-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sessions.toml");
        let text = r#"[[session]]
id = "s1"
name = "Alpha"
host = "192.0.2.1"
"#;
        std::fs::write(&path, text).unwrap();
        let mut s = Store::load(&path).expect("load");
        let e = s.get("s1").expect("s1").clone();
        let before = std::fs::read(&path).unwrap();
        assert!(
            !s.update(e.clone()).expect("update no-op"),
            "no-op returns false"
        );
        let after = std::fs::read(&path).unwrap();
        assert_eq!(before, after, "file bytes must be unchanged on no-op");
    }

    #[test]
    fn sess003_update_scalar_every_other_byte_identical() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-scalar-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sessions.toml");
        let text = r#"[[session]]
id = "s1"
name = "Alpha"
host = "192.0.2.1"
port = 22
"#;
        std::fs::write(&path, text).unwrap();
        let mut s = Store::load(&path).expect("load");
        let mut e = s.get("s1").expect("s1").clone();
        e.port = Some(2222);
        let before = std::fs::read(&path).unwrap();
        assert!(s.update(e.clone()).expect("update"), "update returns true");
        let after = std::fs::read(&path).unwrap();
        // Every line except the port line must be byte-identical.
        let before_text = String::from_utf8_lossy(&before);
        let after_text = String::from_utf8_lossy(&after);
        let before_lines: Vec<&str> = before_text.lines().collect();
        let after_lines: Vec<&str> = after_text.lines().collect();
        assert_eq!(before_lines.len(), after_lines.len());
        for (i, (b, a)) in before_lines.iter().zip(after_lines.iter()).enumerate() {
            if b.contains("port =") {
                assert_eq!(*a, "port = 2222", "line {i}");
            } else {
                assert_eq!(*b, *a, "line {i} must be unchanged");
            }
        }
    }

    #[test]
    fn sess003_update_complex_field_persists_via_full_reserialize() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-ssh-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sessions.toml");
        let text = r#"[[session]]
id = "s1"
name = "Alpha"
host = "192.0.2.1"
"#;
        std::fs::write(&path, text).unwrap();
        let mut s = Store::load(&path).expect("load");
        let mut e = s.get("s1").expect("s1").clone();
        // ssh.compression is a complex field (nested SshOptions): lossless edit cannot touch it,
        // so update() falls back to a full re-serialization and persists it anyway.
        e.ssh.compression = true;
        e.name = "Alpha-2".to_string();
        assert!(s.update(e.clone()).expect("update"));
        let again = Store::load(&path).expect("reload");
        let e2 = again.get("s1").expect("s1");
        assert_eq!(e2.name, "Alpha-2");
        assert_eq!(e2.host, "192.0.2.1");
        assert!(e2.ssh.compression, "compression should be true");
        // A second identical update is a no-op: file bytes untouched.
        let before = std::fs::read_to_string(&path).unwrap();
        assert!(!s.update(e2.clone()).expect("no-op"));
        let after = std::fs::read_to_string(&path).unwrap();
        assert_eq!(before, after);
    }

    #[test]
    fn sess003_update_credential_kept_in_file() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-cred-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sessions.toml");
        let text = r#"[[session]]
id = "s1"
name = "Alpha"
host = "192.0.2.1"
"#;
        std::fs::write(&path, text).unwrap();
        let mut s = Store::load(&path).expect("load");
        let mut e = s.get("s1").expect("s1").clone();
        e.credential = Some("cred-1".to_string());
        assert!(s.update(e.clone()).expect("update"));
        let again = Store::load(&path).expect("reload");
        let e2 = again.get("s1").expect("s1");
        assert_eq!(e2.credential, Some("cred-1".to_string()));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("credential = \"cred-1\""));
    }

    #[test]
    fn sess003_login_steps_round_trip_and_validate() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess107-steps-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sessions.toml");
        let script = "wait \"Password:\"\nsend-secret\nauto-secret on\n";
        let text = format!(
            "[[session]]\nid = \"s1\"\nname = \"Alpha\"\nhost = \"192.0.2.1\"\nssh = {{ login_steps = {script:?} }}\n"
        );
        std::fs::write(&path, text).unwrap();
        let s = Store::load(&path).expect("load");
        let e = s.get("s1").expect("s1");
        let steps = e.ssh.login_steps().expect("valid").expect("parsed");
        assert_eq!(steps.steps.len(), 2);
        assert!(steps.auto_secret);
        assert!(e.ssh.login_steps().unwrap().is_ok());

        let mut broken = e.clone();
        broken.ssh.login_steps = Some("send-secret\nwait\n".to_string());
        assert!(broken.ssh.login_steps().unwrap().is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[allow(unused_imports)]
    fn sess003_uuid_survives_rename_and_move() {
        use crate::linked::*;
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-rename-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        // Export a session to a linked TOML file.
        let mut e = entry("srv-a", "192.0.2.1", None, None);
        e.id = "keep-this-id".to_string();
        e.favorite = true;
        e.environment = Some("prod".to_string());
        let dir_a = dir.join("folder-a");
        std::fs::create_dir_all(&dir_a).unwrap();
        let file_a = dir_a.join("keep-this-id.toml");
        let written = export_tree(&dir_a, &[e.clone()]).unwrap();
        assert_eq!(written.len(), 1);

        // Re-import and check id + favorite are preserved.
        let imported = import_tree(&dir_a).unwrap();
        assert_eq!(imported.len(), 1);
        let e2 = &imported[0];
        assert_eq!(e2.id, "keep-this-id");
        assert!(e2.favorite);
        assert_eq!(e2.environment, Some("prod".to_string()));

        // Move the file to a new location (rename).
        let dir_b = dir.join("folder-b");
        std::fs::create_dir_all(&dir_b).unwrap();
        let file_b = dir_b.join("srv-a-moved.toml");
        std::fs::rename(&file_a, &file_b).unwrap();

        // Re-import from the new location: id survives the move.
        let imported2 = import_tree(&dir_b).unwrap();
        assert_eq!(imported2.len(), 1);
        let e3 = &imported2[0];
        assert_eq!(e3.id, "keep-this-id");
        assert!(e3.favorite);
        assert_eq!(e3.environment, Some("prod".to_string()));

        // Note: favorites are preserved because they're an Entry field. Workspaces, tunnels and
        // known-host links are not stored in the sessions crate (they live in other crates), so
        // their attachment across rename/move is handled by those crates, not by this test.
    }

    #[test]
    fn sess003_load_linked_entries_marked_read_only() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-linkedload-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        // One linked session file in a sub-folder of the tree.
        let sub = dir.join("DC-East").join("Firewalls");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(
            sub.join("srv-a.toml"),
            r#"[[session]]
id = "keep-this-id"
name = "srv-a"
host = "192.0.2.1"
port = 22
"#,
        )
        .unwrap();

        let loaded = Store::load_linked_entries(&dir).unwrap();
        assert_eq!(loaded.len(), 1);
        let e = &loaded[0];
        assert_eq!(e.id, "keep-this-id");
        assert_eq!(e.name, "srv-a");
        assert_eq!(e.host, "192.0.2.1");
        assert_eq!(e.port, Some(22));
        assert_eq!(e.origin, Origin::Linked);
        // A linked entry is never Saved, so the desktop treats it read-only.
        assert_ne!(e.origin, Origin::Saved);
    }

    #[test]
    fn sess003_load_linked_entries_refuses_malformed() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-linkedbad-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("broken.toml"), "not valid toml [[[").unwrap();

        assert!(Store::load_linked_entries(&dir).is_err());
    }

    #[test]
    fn sess003_override_hash_unchanged() {
        use crate::linked::*;
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-ovhash-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let toml_path = dir.join("sessions.toml");
        std::fs::write(
            &toml_path,
            "[[session]]\nid = \"s1\"\nname = \"Alpha\"\nhost = \"192.0.2.1\"\n",
        )
        .unwrap();

        fn hash_of(path: &std::path::Path) -> u64 {
            let bytes = std::fs::read(path).unwrap();
            let mut h = DefaultHasher::new();
            bytes.hash(&mut h);
            h.finish()
        }

        let before = hash_of(&toml_path);

        let db_path = dir.join("overrides.db");
        let mut ov = Overrides::open(db_path.as_path()).unwrap();

        // Write, change, remove overrides - TOML file must be untouched.
        ov.set("s1", Some("admin"), Some("my-key")).unwrap();
        assert_eq!(hash_of(&toml_path), before);
        ov.set("s1", Some("root"), None).unwrap();
        assert_eq!(hash_of(&toml_path), before);
        assert!(ov.remove("s1").unwrap());
        assert_eq!(hash_of(&toml_path), before);

        // Verify file content is byte-identical.
        assert_eq!(
            std::fs::read_to_string(&toml_path).unwrap(),
            "[[session]]\nid = \"s1\"\nname = \"Alpha\"\nhost = \"192.0.2.1\"\n"
        );
    }

    #[test]
    fn sess003_export_import_all_fields() {
        use crate::linked::*;
        let mut entries = Vec::new();

        let mut e1 = entry("srv-a", "192.0.2.1", Some("ops"), Some(22));
        e1.id = "id-a".to_string();
        e1.folder = vec!["DC-East".to_string(), "Firewalls".to_string()];
        e1.jump = Some("jump-host".to_string());
        e1.identity_file = Some("/home/ops/.ssh/id_ed25519".to_string());
        e1.credential = Some("cred-ops".to_string());
        e1.environment = Some("prod".to_string());
        e1.notes = Some("prod firewall".to_string());
        e1.kind = Kind::Ssh;
        e1.working_dir = Some("/var/www".to_string());
        e1.shell = Some("/bin/bash".to_string());
        e1.wsl_distro = Some("Ubuntu".to_string());
        e1.favorite = true;
        e1.prevent_close = true;
        e1.term = Some("xterm-256color".to_string());
        e1.order = Some(5);
        e1.ssh.compression = true;
        e1.ssh.x11 = true;
        e1.ssh.keepalive_secs = Some(30);
        e1.ssh.remote_command = Some("sudo -i".to_string());
        e1.ssh.connect_timeout_secs = Some(10);
        e1.serial.port = "COM3".to_string();
        e1.serial.baud = 115200;
        e1.ssh.engine = crate::Engine::Builtin;
        e1.log.mode = crate::LogMode::Always;
        e1.highlight.enabled = Some(true);
        e1.term_settings = Some(crate::TermSettings {
            backspace_mode: crate::BackspaceMode::Del,
            delete_mode: crate::DeleteMode::Del,
            keypad_mode: crate::KeypadMode::Application,
            answerback: Some("MYTERM".to_string()),
            charset: crate::Charset::Cp1252,
        });
        entries.push(e1);

        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-allfields-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let written = export_tree(&dir, &entries).unwrap();
        assert_eq!(written.len(), 1);

        let imported = import_tree(&dir).unwrap();
        assert_eq!(imported.len(), 1);
        let a = &imported[0];
        assert_eq!(a.id, "id-a");
        assert_eq!(a.name, "srv-a");
        assert_eq!(a.host, "192.0.2.1");
        assert_eq!(a.user, Some("ops".to_string()));
        assert_eq!(a.port, Some(22));
        assert_eq!(a.jump, Some("jump-host".to_string()));
        assert_eq!(
            a.identity_file,
            Some("/home/ops/.ssh/id_ed25519".to_string())
        );
        assert_eq!(a.credential, Some("cred-ops".to_string()));
        assert_eq!(a.environment, Some("prod".to_string()));
        assert_eq!(a.notes, Some("prod firewall".to_string()));
        assert_eq!(
            a.folder,
            vec!["DC-East".to_string(), "Firewalls".to_string()]
        );
        assert_eq!(a.kind, Kind::Ssh);
        assert_eq!(a.working_dir, Some("/var/www".to_string()));
        assert_eq!(a.shell, Some("/bin/bash".to_string()));
        assert_eq!(a.wsl_distro, Some("Ubuntu".to_string()));
        assert!(a.favorite);
        assert!(a.prevent_close);
        assert_eq!(a.term, Some("xterm-256color".to_string()));
        assert_eq!(a.order, Some(5));
        assert!(a.ssh.compression);
        assert!(a.ssh.x11);
        assert_eq!(a.ssh.keepalive_secs, Some(30));
        assert_eq!(a.ssh.remote_command, Some("sudo -i".to_string()));
        assert_eq!(a.ssh.connect_timeout_secs, Some(10));
        assert_eq!(a.serial.port, "COM3");
        assert_eq!(a.serial.baud, 115200);
        assert_eq!(a.log.mode, crate::LogMode::Always);
        assert_eq!(a.highlight.enabled, Some(true));
    }

    #[test]
    #[allow(unused_imports)]
    fn sess003_convert_folder_keeps_all_no_duplicates() {
        use crate::linked::*;
        let mut entries = Vec::new();
        let mut e1 = entry("srv-a", "192.0.2.1", None, None);
        e1.id = "id-a".to_string();
        e1.folder = vec!["DC-East".to_string()];
        entries.push(e1);
        let mut e2 = entry("srv-b", "192.0.2.2", None, None);
        e2.id = "id-b".to_string();
        e2.folder = vec!["DC-East".to_string(), "Racks".to_string()];
        entries.push(e2);
        let mut e3 = entry("srv-c", "192.0.2.3", None, None);
        e3.id = "id-c".to_string();
        e3.folder = vec!["DC-West".to_string()];
        entries.push(e3);

        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess003-convert2-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let exported = convert_folder_to_linked(&entries, &["DC-East".to_string()], &dir).unwrap();
        assert_eq!(exported.len(), 2);
        let mut ids: Vec<_> = exported.clone();
        ids.sort();
        assert_eq!(ids, vec!["id-a", "id-b"]);

        // Re-import and verify all sessions from the folder are present, no duplicates.
        let imported = import_tree(&dir).unwrap();
        assert_eq!(imported.len(), 2);
        let mut imported_ids: Vec<_> = imported.iter().map(|e| e.id.clone()).collect();
        imported_ids.sort();
        assert_eq!(imported_ids, vec!["id-a".to_string(), "id-b".to_string()]);
    }
}

fn push_str(
    changes: &mut Vec<(String, Option<linked::FieldValue>)>,
    key: &str,
    old: &str,
    new: &str,
) {
    if old != new {
        changes.push((
            key.to_string(),
            Some(linked::FieldValue::String(new.to_string())),
        ));
    }
}

fn push_opt_str(
    changes: &mut Vec<(String, Option<linked::FieldValue>)>,
    key: &str,
    old: &Option<String>,
    new: &Option<String>,
) {
    if old != new {
        match new {
            Some(v) => changes.push((key.to_string(), Some(linked::FieldValue::String(v.clone())))),
            None => changes.push((key.to_string(), None)),
        }
    }
}

fn push_opt_int(
    changes: &mut Vec<(String, Option<linked::FieldValue>)>,
    key: &str,
    old: &Option<u64>,
    new: &Option<u64>,
) {
    if old != new {
        match new {
            Some(v) => changes.push((key.to_string(), Some(linked::FieldValue::Int(*v)))),
            None => changes.push((key.to_string(), None)),
        }
    }
}

fn push_bool_default_off(
    changes: &mut Vec<(String, Option<linked::FieldValue>)>,
    key: &str,
    old: bool,
    new: bool,
) {
    if old != new {
        changes.push((key.to_string(), Some(linked::FieldValue::Bool(new))));
    }
}

fn push_kind(
    changes: &mut Vec<(String, Option<linked::FieldValue>)>,
    key: &str,
    old: &Kind,
    new: &Kind,
) {
    if old != new {
        changes.push((
            key.to_string(),
            Some(linked::FieldValue::String(new.name().to_string())),
        ));
    }
}

fn push_folder(
    changes: &mut Vec<(String, Option<linked::FieldValue>)>,
    key: &str,
    old: &Vec<String>,
    new: &Vec<String>,
) {
    if old != new {
        changes.push((key.to_string(), Some(linked::FieldValue::List(new.clone()))));
    }
}

#[allow(clippy::type_complexity)]
fn scalar_changes(
    old: &Entry,
    new: &Entry,
) -> Result<Option<Vec<(String, Option<linked::FieldValue>)>>, Error> {
    let mut changes: Vec<(String, Option<linked::FieldValue>)> = Vec::new();
    let mut complex: Vec<&'static str> = Vec::new();
    push_str(&mut changes, "name", &old.name, &new.name);
    push_str(&mut changes, "host", &old.host, &new.host);
    push_opt_str(&mut changes, "user", &old.user, &new.user);
    push_opt_int(
        &mut changes,
        "port",
        &old.port.map(|p| p as u64),
        &new.port.map(|p| p as u64),
    );
    push_opt_str(&mut changes, "jump", &old.jump, &new.jump);
    push_opt_str(
        &mut changes,
        "identity_file",
        &old.identity_file,
        &new.identity_file,
    );
    push_opt_str(&mut changes, "credential", &old.credential, &new.credential);
    push_opt_str(
        &mut changes,
        "environment",
        &old.environment,
        &new.environment,
    );
    push_opt_str(&mut changes, "notes", &old.notes, &new.notes);
    push_kind(&mut changes, "kind", &old.kind, &new.kind);
    push_opt_str(
        &mut changes,
        "working_dir",
        &old.working_dir,
        &new.working_dir,
    );
    push_opt_str(&mut changes, "shell", &old.shell, &new.shell);
    push_opt_str(&mut changes, "wsl_distro", &old.wsl_distro, &new.wsl_distro);
    push_bool_default_off(&mut changes, "favorite", old.favorite, new.favorite);
    push_bool_default_off(
        &mut changes,
        "prevent_close",
        old.prevent_close,
        new.prevent_close,
    );
    push_bool_default_off(&mut changes, "scp_only", old.scp_only, new.scp_only);
    push_opt_str(&mut changes, "term", &old.term, &new.term);
    push_opt_int(
        &mut changes,
        "order",
        &old.order.map(|o| o as u64),
        &new.order.map(|o| o as u64),
    );
    push_folder(&mut changes, "folder", &old.folder, &new.folder);
    if old.ssh != new.ssh {
        complex.push("ssh");
    }
    if old.serial != new.serial {
        complex.push("serial");
    }
    if old.desktop != new.desktop {
        complex.push("desktop");
    }
    if old.legacy != new.legacy {
        complex.push("legacy");
    }
    if old.log != new.log {
        complex.push("log");
    }
    if old.paste != new.paste {
        complex.push("paste");
    }
    if old.highlight != new.highlight {
        complex.push("highlight");
    }
    if old.term_settings != new.term_settings {
        complex.push("term_settings");
    }
    if old.title_policy != new.title_policy {
        complex.push("title_policy");
    }
    if !complex.is_empty() {
        return Err(Error::Invalid(format!(
            "not lossless: complex fields changed: {}",
            complex.join(", ")
        )));
    }
    if changes.is_empty() {
        Ok(None)
    } else {
        Ok(Some(changes))
    }
}

pub mod safety_policy;

#[cfg(test)]
mod title_policy_tests {
    use super::*;

    fn entry() -> Entry {
        Entry {
            id: "s1".into(),
            name: "web".into(),
            host: "example.test".into(),
            ..Default::default()
        }
    }

    #[test]
    fn title_policy_defaults_to_session_name_and_round_trips() {
        assert_eq!(TitlePolicy::default(), TitlePolicy::SessionName);
        let e = entry();
        assert_eq!(e.title_policy, TitlePolicy::SessionName);
        let json = serde_json::to_string(&e).expect("serialize");
        assert!(
            json.contains("\"title_policy\":\"SessionName\""),
            "the default is written explicitly: {json}"
        );
        let back: Entry = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, e);
    }

    #[test]
    fn title_policy_survives_a_store_round_trip() {
        let path =
            std::env::temp_dir().join(format!("myterm-title-policy-{}.toml", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut store = Store::load(&path).expect("empty store");
        let mut e = entry();
        e.title_policy = TitlePolicy::Locked;
        let id = store.add(e).expect("add");
        store.save().expect("save");
        let back = Store::load(&path).expect("reload");
        let policy = back
            .entries()
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.title_policy);
        assert_eq!(policy, Some(TitlePolicy::Locked));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn osc_title_and_locked_survive_a_round_trip() {
        for p in [TitlePolicy::OscTitle, TitlePolicy::Locked] {
            let mut e = entry();
            e.title_policy = p;
            let json = serde_json::to_string(&e).expect("serialize");
            let back: Entry = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(back.title_policy, p, "{json}");
        }
    }
}
