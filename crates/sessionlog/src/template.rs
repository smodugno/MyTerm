//! Log file names from a template such as `{folder}/{host}_{user}_{date}_{time}.log` (REG-023, REG-042).
//!
//! Placeholders: `{folder}` (the saved session's folder path; its `/` make sub-folders), `{host}`, `{user}`,
//! `{session}` (the session or tab name), `{date}` (`YYYY-MM-DD`), `{time}` (`HHMMSS`), `{pid}` (MyTerm's process
//! id), `{year}`, `{month}`, `{day}`, `{port}`. Both `/` and `\` in the template's own text separate folders, so one
//! template works on every OS. Values never add folders (except `{folder}`): a `/` in a host name is replaced like any
//! other invalid character. PuTTY's `&H &Y &M &D &T &P` codes are not read here (a literal `&` stays a `&`);
//! [`from_putty`] converts a PuTTY log file name explicitly.
//!
//! The file name always ends in `.log` or `.txt` (`.log` is added otherwise): a session file can choose where a log
//! goes, and the remote host chooses its bytes, so a log must never be able to become `authorized_keys`, a shell rc
//! file or a launch agent (SESSION_LOGGING_R1 M1).
//!
//! The result is always a relative path below the log folder: `.` and `..` pieces, empty pieces, a leading `/` and
//! drive prefixes are dropped, so neither the template nor a session's name can point outside it. Each piece then
//! has the characters that are invalid on the target OS replaced with `_` (Windows: `<>:"/\|?*` and controls, a
//! trailing dot or space, the reserved device names `CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9` with
//! any extension; Unix: `/`, NUL and controls). Non-ASCII text (Cyrillic, CJK, accents) is kept as it is, and long
//! pieces are cut at a character boundary.

use std::fmt;
use std::path::{Component, PathBuf};

/// Default template: one folder per saved-session folder, a file per session start.
pub const DEFAULT_TEMPLATE: &str = "{folder}/{session}_{date}_{time}.log";

/// Longest piece in bytes (file systems allow 255; room is left for the rotation and collision suffixes).
pub const MAX_PIECE: usize = 200;

/// File name used when a template expands to no name at all.
const FALLBACK_NAME: &str = "session.log";

/// Which OS's file-name rules apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Unix,
    Windows,
}

impl Os {
    /// The rules of the OS this build runs on.
    pub const CURRENT: Os = if cfg!(windows) { Os::Windows } else { Os::Unix };
}

/// The values a template can use. Empty values expand to nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Names {
    /// Folder path of the saved session, pieces joined with `/` (`"DC-East/Core"`); empty at the top level.
    pub folder: String,
    pub host: String,
    pub user: String,
    pub session: String,
    /// The port the session connects to (`22`, `23`, …); empty when there is none (local shell, serial).
    pub port: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateError {
    /// `{name}` that is not one of the placeholders.
    Unknown(String),
    /// A `{` without its `}`.
    Unclosed,
    Empty,
}

impl fmt::Display for TemplateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TemplateError::Unknown(n) => {
                write!(f, "unknown placeholder {{{n}}} (use {PLACEHOLDERS})")
            }
            TemplateError::Unclosed => f.write_str("a { has no closing }"),
            TemplateError::Empty => f.write_str("the file name template is empty"),
        }
    }
}

impl std::error::Error for TemplateError {}

/// The placeholder names, for help text and errors.
pub const PLACEHOLDERS: &str =
    "folder, host, user, session, port, date, time, year, month, day, pid";

/// PuTTY's log file name codes and what each becomes here (help text and [`from_putty`]).
pub const PUTTY_CODES: [(&str, &str); 6] = [
    ("&H", "{host}"),
    ("&Y", "{year}"),
    ("&M", "{month}"),
    ("&D", "{day}"),
    ("&T", "{time}"),
    ("&P", "{port}"),
];

/// Whether `s` looks like a PuTTY log file name (contains one of `&H &Y &M &D &T &P`).
pub fn has_putty_codes(s: &str) -> bool {
    PUTTY_CODES.iter().any(|(code, _)| s.contains(code))
}

/// Converts a PuTTY log file name (`&H-&Y&M&D-&T.log`) to a template: the codes become placeholders, `&&` becomes
/// `&`, and braces (which PuTTY treats as text, but which start a placeholder here) become parentheses. Any other
/// `&x` is kept as it is, as PuTTY does.
pub fn from_putty(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '{' => out.push('('),
            '}' => out.push(')'),
            '&' => match it.peek().copied() {
                Some('&') => {
                    it.next();
                    out.push('&');
                }
                Some(k) => match PUTTY_CODES
                    .iter()
                    .find(|(code, _)| code.chars().nth(1) == Some(k))
                {
                    Some((_, p)) => {
                        it.next();
                        out.push_str(p);
                    }
                    None => out.push('&'),
                },
                None => out.push('&'),
            },
            c => out.push(c),
        }
    }
    out
}

/// Checks a template without expanding it (Settings validation).
pub fn validate(template: &str) -> Result<(), TemplateError> {
    expand(
        template,
        &Names::default(),
        &jiff::Timestamp::UNIX_EPOCH.to_zoned_datetime(jiff::tz::TimeZone::UTC),
        0,
        Os::CURRENT,
    )
    .map(|_| ())
}

/// Expands `template` for a session started at `when` (its time zone is the one shown in `{date}` / `{time}`).
/// The result is relative and contains only normal pieces (see the module documentation).
pub fn expand(
    template: &str,
    names: &Names,
    when: &jiff::ZonedDateTime,
    pid: u32,
    os: Os,
) -> Result<PathBuf, TemplateError> {
    if template.trim().is_empty() {
        return Err(TemplateError::Empty);
    }
    let mut pieces: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut rest = template;
    while let Some(i) = rest.find(['{', '/', '\\']) {
        cur.push_str(&rest[..i]);
        let c = rest.as_bytes()[i];
        rest = &rest[i + 1..];
        if c != b'{' {
            pieces.push(std::mem::take(&mut cur));
            continue;
        }
        let Some(end) = rest.find('}') else {
            return Err(TemplateError::Unclosed);
        };
        let name = &rest[..end];
        rest = &rest[end + 1..];
        match name {
            "folder" => {
                // The folder path is the only value that makes folders.
                let mut parts = names.folder.split(['/', '\\']);
                if let Some(first) = parts.next() {
                    cur.push_str(first);
                }
                for p in parts {
                    pieces.push(std::mem::take(&mut cur));
                    cur.push_str(p);
                }
            }
            "host" => push_value(&mut cur, &names.host),
            "user" => push_value(&mut cur, &names.user),
            "session" => push_value(&mut cur, &names.session),
            "date" => cur.push_str(&when.strftime("%Y-%m-%d").to_string()),
            "time" => cur.push_str(&when.strftime("%H%M%S").to_string()),
            "pid" => cur.push_str(&pid.to_string()),
            "year" => cur.push_str(&when.strftime("%Y").to_string()),
            "month" => cur.push_str(&when.strftime("%m").to_string()),
            "day" => cur.push_str(&when.strftime("%d").to_string()),
            "port" => push_value(&mut cur, &names.port),
            other => return Err(TemplateError::Unknown(other.to_string())),
        }
    }
    cur.push_str(rest);
    pieces.push(cur);

    let ends_in_folder = pieces.last().is_some_and(|p| p.is_empty());
    let mut out = PathBuf::new();
    let mut kept = 0usize;
    for p in &pieces {
        let mut s = sanitize_piece(p, os);
        if s.is_empty() || s == "." || s == ".." {
            continue;
        }
        // Defence in depth: the piece must be exactly one plain name on the OS this runs on, whatever rules were
        // asked for (Unix rules keep `C:`, which a Windows host reads as a drive; CI windows-latest).
        if !is_one_normal_component(&s) {
            s = sanitize_piece(&s, Os::Windows);
            if s.is_empty() || !is_one_normal_component(&s) {
                continue;
            }
        }
        out.push(s);
        kept += 1;
    }
    if kept == 0 || ends_in_folder {
        out.push(FALLBACK_NAME);
    }
    force_log_extension(&mut out);
    debug_assert!(out.components().all(|c| matches!(c, Component::Normal(_))));
    Ok(out)
}

/// Extensions a log or saved output may have; anything else gets `.log` added.
const SAFE_EXTENSIONS: [&str; 2] = ["log", "txt"];

/// Makes the last piece end in `.log` or `.txt` (`.LOG` counts), adding `.log` when it doesn't.
fn force_log_extension(p: &mut PathBuf) {
    let ok = p
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| SAFE_EXTENSIONS.iter().any(|s| e.eq_ignore_ascii_case(s)));
    if !ok && let Some(name) = p.file_name() {
        let mut n = name.to_os_string();
        n.push(".log");
        p.set_file_name(n);
    }
}

fn is_one_normal_component(piece: &str) -> bool {
    let mut c = std::path::Path::new(piece).components();
    matches!((c.next(), c.next()), (Some(Component::Normal(_)), None))
}

/// A value inside one piece: its separators are not folders, so they become `_` here already.
fn push_value(cur: &mut String, v: &str) {
    for ch in v.chars() {
        cur.push(if ch == '/' || ch == '\\' { '_' } else { ch });
    }
}

/// One file or folder name made valid for `os` (see the module documentation). May return "" / "." / ".."
/// (the caller drops those).
pub fn sanitize_piece(piece: &str, os: Os) -> String {
    let mut s: String = piece
        .chars()
        .map(|ch| {
            let bad = ch.is_control()
                || match os {
                    Os::Unix => ch == '/',
                    Os::Windows => {
                        matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
                    }
                };
            if bad { '_' } else { ch }
        })
        .collect();
    if s == "." || s == ".." {
        return s;
    }
    if os == Os::Windows {
        // Windows drops trailing dots and spaces, which would make two names the same (or "..").
        let t = s.trim_end_matches(['.', ' ']).len();
        s.truncate(t);
        let stem = s.split('.').next().unwrap_or("").trim_end_matches(' ');
        if is_reserved_windows(stem) {
            s.insert(0, '_');
        }
    }
    truncate_utf8(&mut s, MAX_PIECE);
    if os == Os::Windows {
        let t = s.trim_end_matches(['.', ' ']).len();
        s.truncate(t);
    }
    s
}

fn is_reserved_windows(stem: &str) -> bool {
    let up = stem.to_ascii_uppercase();
    matches!(up.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((up.starts_with("COM") || up.starts_with("LPT"))
            && up.len() == 4
            && matches!(up.as_bytes()[3], b'1'..=b'9'))
}

fn truncate_utf8(s: &mut String, max: usize) {
    if s.len() <= max {
        return;
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s.truncate(end);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn when() -> jiff::ZonedDateTime {
        "2026-11-28T14:03:07+01:00[+01:00]".parse().expect("zoned")
    }

    fn names() -> Names {
        Names {
            folder: "DC-East/Core".into(),
            host: "sw1.example.test".into(),
            user: "ops".into(),
            session: "Core switch".into(),
            port: "22".into(),
        }
    }

    fn exp(t: &str, n: &Names, os: Os) -> String {
        expand(t, n, &when(), 4242, os)
            .expect("expands")
            .to_string_lossy()
            .replace('\\', "/")
    }

    #[test]
    fn placeholders_expand_and_the_folder_makes_folders() {
        assert_eq!(
            exp(
                "{folder}/{host}_{user}_{date}_{time}.log",
                &names(),
                Os::Unix
            ),
            "DC-East/Core/sw1.example.test_ops_2026-11-28_140307.log"
        );
        assert_eq!(
            exp("{session}-{pid}.log", &names(), Os::Unix),
            "Core switch-4242.log"
        );
        let top = Names {
            folder: String::new(),
            ..names()
        };
        assert_eq!(
            exp(DEFAULT_TEMPLATE, &top, Os::Unix),
            "Core switch_2026-11-28_140307.log"
        );
        // Backslashes separate folders in the template text on every OS.
        assert_eq!(exp("logs\\{user}.log", &names(), Os::Unix), "logs/ops.log");
    }

    #[test]
    fn no_piece_can_leave_the_log_folder() {
        let evil = Names {
            folder: "../../etc".into(),
            host: "../../../tmp/x".into(),
            user: "..".into(),
            session: "/abs/olute".into(),
            port: "../22".into(),
        };
        for t in [
            "{folder}/{host}.log",
            "/{session}.log",
            "../../{user}/{host}",
            "C:\\Windows\\{user}.log",
            "{user}",
            "./././{folder}/..",
        ] {
            for os in [Os::Unix, Os::Windows] {
                let p = expand(t, &evil, &when(), 1, os).expect("expands");
                assert!(!p.as_os_str().is_empty(), "{t}");
                assert!(!p.is_absolute(), "{t} -> {p:?}");
                assert!(
                    p.components().all(|c| matches!(c, Component::Normal(_))),
                    "{t} -> {p:?}"
                );
                assert!(
                    p.components()
                        .all(|c| c.as_os_str() != ".." && c.as_os_str() != "."),
                    "{t} -> {p:?}"
                );
            }
        }
        assert_eq!(
            exp("{host}.log", &evil, Os::Unix),
            ".._.._.._tmp_x.log",
            "a host value's slashes never make folders"
        );
    }

    #[test]
    fn windows_invalid_characters_and_reserved_names_are_replaced() {
        let n = Names {
            host: "fe80::1%en0".into(),
            user: "dom\\ad|min".into(),
            session: "a<b>c\"d?e*f".into(),
            folder: "CON/aux.d/Lpt1".into(),
            port: String::new(),
        };
        assert_eq!(
            exp("{folder}/{host}_{user}_{session}.log", &n, Os::Windows),
            "_CON/_aux.d/_Lpt1/fe80__1%en0_dom_ad_min_a_b_c_d_e_f.log"
        );
        // The same names on Unix keep everything but the slash.
        assert_eq!(
            exp("{host}_{user}.log", &n, Os::Unix),
            "fe80::1%en0_dom_ad|min.log"
        );
        assert_eq!(sanitize_piece("nul.txt", Os::Windows), "_nul.txt");
        assert_eq!(sanitize_piece("COM10", Os::Windows), "COM10");
        assert_eq!(sanitize_piece("console", Os::Windows), "console");
        assert_eq!(sanitize_piece("name. . ", Os::Windows), "name");
        assert_eq!(sanitize_piece("a\tb\u{7}", Os::Unix), "a_b_");
    }

    #[test]
    fn non_ascii_is_kept_and_long_pieces_cut_on_a_character_boundary() {
        let n = Names {
            folder: "Дата-центр/東京".into(),
            host: "routeur-é".into(),
            user: "пользователь".into(),
            session: "セッション".into(),
            port: String::new(),
        };
        for os in [Os::Unix, Os::Windows] {
            assert_eq!(
                exp("{folder}/{session}_{user}@{host}.log", &n, os),
                "Дата-центр/東京/セッション_пользователь@routeur-é.log"
            );
        }
        let long = "ж".repeat(300);
        let s = sanitize_piece(&long, Os::Unix);
        assert!(s.len() <= MAX_PIECE && s.chars().all(|c| c == 'ж'));
    }

    #[test]
    fn bad_templates_are_reported() {
        assert_eq!(
            validate("{hostname}.log"),
            Err(TemplateError::Unknown("hostname".into()))
        );
        assert_eq!(validate("{host.log"), Err(TemplateError::Unclosed));
        assert_eq!(validate("  "), Err(TemplateError::Empty));
        assert_eq!(validate(DEFAULT_TEMPLATE), Ok(()));
        // A template that names only a folder still gets a file name.
        assert_eq!(
            exp("{folder}/", &names(), Os::Unix),
            "DC-East/Core/session.log"
        );
        assert_eq!(exp("..", &names(), Os::Unix), "session.log");
    }

    #[test]
    fn date_parts_and_port_expand() {
        assert_eq!(
            exp(
                "{host}-{year}{month}{day}-{time}:{port}.log",
                &names(),
                Os::Unix
            ),
            "sw1.example.test-20261128-140307:22.log"
        );
        assert_eq!(
            exp("{host}_{port}.log", &names(), Os::Windows),
            "sw1.example.test_22.log"
        );
    }

    /// SESSION_LOGGING_R1 M1: whatever a session file says, a log is never a key file, rc file or launch agent.
    #[test]
    fn the_file_name_always_ends_in_log_or_txt() {
        for (t, want) in [
            ("authorized_keys", "authorized_keys.log"),
            (".ssh/authorized_keys", ".ssh/authorized_keys.log"),
            (".zshenv", ".zshenv.log"),
            (
                "Library/LaunchAgents/x.plist",
                "Library/LaunchAgents/x.plist.log",
            ),
            ("run.bat", "run.bat.log"),
            ("{host}.LOG", "sw1.example.test.LOG"),
            ("{host}.txt", "sw1.example.test.txt"),
            ("{host}.log", "sw1.example.test.log"),
        ] {
            for os in [Os::Unix, Os::Windows] {
                assert_eq!(exp(t, &names(), os), want, "{t} on {os:?}");
            }
        }
    }

    #[test]
    fn putty_names_convert_to_templates() {
        assert_eq!(
            from_putty("&H-&Y&M&D-&T.log"),
            "{host}-{year}{month}{day}-{time}.log"
        );
        assert_eq!(from_putty("putty_&P.log"), "putty_{port}.log");
        assert_eq!(from_putty("R&&D {x}.log"), "R&D (x).log");
        assert_eq!(from_putty("a&zb&"), "a&zb&");
        assert!(has_putty_codes("C:\\logs\\&H.log"));
        assert!(!has_putty_codes("R&B ops.log"));
        // A converted name is a valid template and expands like PuTTY would name it.
        let t = from_putty("&H_&Y-&M-&D_&T.log");
        assert_eq!(validate(&t), Ok(()));
        assert_eq!(
            exp(&t, &names(), Os::Unix),
            "sw1.example.test_2026-11-28_140307.log"
        );
        // A literal & in a template stays a &.
        assert_eq!(exp("R&D_&H.log", &names(), Os::Unix), "R&D_&H.log");
    }
}
