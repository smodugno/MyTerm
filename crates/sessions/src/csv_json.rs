//! Session import from CSV and JSON files (SESS-007): a server list kept in a spreadsheet or exported from a CMDB.
//! The columns (CSV) or keys (JSON) and their other names are in `docs/user/IMPORT_CSV_JSON.md`.
//!
//! - CSV: the first line names the columns, in any order and case. The separator (comma, semicolon or tab) is
//!   taken from that line, so a list saved by Excel with a semicolon reads as well. Quoted values may hold the
//!   separator, quotes (`""`) and line breaks.
//! - JSON: a list of objects, or an object whose `"sessions"` is that list. Values are text or numbers.
//!
//! Nothing is written here: like the other importers this returns entries for the preview, and every row that
//! can't become a session is listed with its line (CSV) or entry number (JSON) and the reason, before anything is
//! saved. Passwords are never imported: a `password` column is counted, never read into a session.
//!
//! Security (REG-025, untrusted input): never panics; files over [`MAX_FILE_BYTES`] and text that isn't UTF-8 are
//! refused; at most [`MAX_COLUMNS`] columns and [`MAX_SESSIONS`] rows are read; a value over [`MAX_FIELD_BYTES`]
//! makes its row invalid; JSON nested deeper than serde_json's limit (128) is refused. Hosts and users are checked
//! like the other importers (no control characters, no leading `-`).

use crate::putty::{
    Import, ImportError, MAX_FIELD_BYTES, MAX_FILE_BYTES, MAX_FOLDER_DEPTH, MAX_SESSIONS, Skipped,
    check_host, check_name, check_user, display_name, parse_port, read_bounded,
};
use crate::{Entry, Kind};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The [`Skipped::kind`] of a row that can't become a session; its reason starts with the line or entry number.
pub const INVALID: &str = "invalid";
/// Columns read from a CSV header (or keys listed as not used from JSON).
pub const MAX_COLUMNS: usize = 64;
const MAX_ENV_LEN: usize = 12;
const MAX_JUMP_LEN: usize = 1024;
const MAX_KEY_LEN: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Col {
    Name,
    Kind,
    Host,
    Port,
    User,
    Folder,
    Env,
    Notes,
    Jump,
    Key,
    Password,
}

impl Col {
    fn key(self) -> &'static str {
        match self {
            Col::Name => "name",
            Col::Kind => "type",
            Col::Host => "host",
            Col::Port => "port",
            Col::User => "user",
            Col::Folder => "folder",
            Col::Env => "environment",
            Col::Notes => "notes",
            Col::Jump => "jump",
            Col::Key => "identity_file",
            Col::Password => "password",
        }
    }
}

/// The column a header (or JSON key) names: case, spaces, `-` and `.` don't matter.
fn column(header: &str) -> Option<Col> {
    let h: String = header
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if matches!(c, ' ' | '-' | '.') { '_' } else { c })
        .collect();
    Some(match h.as_str() {
        "name" | "session" | "session_name" | "label" | "title" => Col::Name,
        "type" | "kind" | "protocol" | "session_type" => Col::Kind,
        "host" | "hostname" | "host_name" | "address" | "ip" | "ip_address" | "server" => Col::Host,
        "port" => Col::Port,
        "user" | "username" | "user_name" | "login" => Col::User,
        "folder" | "path" | "group" | "directory" => Col::Folder,
        "environment" | "env" => Col::Env,
        "notes" | "note" | "comment" | "comments" | "description" => Col::Notes,
        "jump" | "jump_host" | "jumphost" | "proxyjump" | "proxy_jump" | "gateway" => Col::Jump,
        "identity_file" | "identityfile" | "key" | "private_key" | "key_file" => Col::Key,
        "password" | "pass" | "passwd" | "secret" => Col::Password,
        _ => return None,
    })
}

/// Reads and parses the file at `path` (at most [`MAX_FILE_BYTES`]).
pub fn parse_file(path: &Path) -> Result<Import, ImportError> {
    let bytes = read_bounded(path, MAX_FILE_BYTES)
        .map_err(|e| ImportError::Io(path.to_path_buf(), e))?
        .ok_or(ImportError::TooLarge(MAX_FILE_BYTES))?;
    parse_bytes(&bytes)
}

/// Parses a CSV or JSON file: JSON when its first character (after a BOM and spaces) is `[` or `{`.
pub fn parse_bytes(bytes: &[u8]) -> Result<Import, ImportError> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(ImportError::TooLarge(MAX_FILE_BYTES));
    }
    let text = std::str::from_utf8(bytes).map_err(|e| {
        ImportError::Malformed(format!(
            "the file isn't UTF-8 text (at byte {}): save it as UTF-8 (in Excel: CSV UTF-8)",
            e.valid_up_to()
        ))
    })?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    match text.trim_start().chars().next() {
        Some('[' | '{') => parse_json(text),
        Some(_) => parse_csv(text),
        None => Err(ImportError::Malformed("the file is empty".into())),
    }
}

/// Comma, semicolon or tab: whichever appears most often outside quotes in the first line (comma when none does).
fn guess_delimiter(text: &str) -> u8 {
    let first = text.lines().next().unwrap_or("");
    let mut quoted = false;
    let mut n = [0usize; 3];
    for ch in first.chars() {
        match ch {
            '"' => quoted = !quoted,
            ',' if !quoted => n[0] += 1,
            ';' if !quoted => n[1] += 1,
            '\t' if !quoted => n[2] += 1,
            _ => {}
        }
    }
    let best = (0..3)
        .max_by_key(|&i| (n[i], std::cmp::Reverse(i)))
        .unwrap_or(0);
    if n[best] == 0 { b',' } else { b",;\t"[best] }
}

/// The column of each header (`None`: not used), and the notes for headers that are not used.
fn map_headers<'a>(headers: impl Iterator<Item = &'a str>) -> (Vec<Option<Col>>, Vec<String>) {
    let mut seen = BTreeSet::new();
    let mut cols = Vec::new();
    let mut notes = Vec::new();
    for h in headers {
        match column(h) {
            Some(c) if seen.insert(c) => cols.push(Some(c)),
            Some(c) => {
                cols.push(None);
                notes.push(format!(
                    "column `{}` (a second {} column; the first one is used)",
                    display_name(h),
                    c.key()
                ));
            }
            None => {
                cols.push(None);
                if !h.trim().is_empty() {
                    notes.push(format!("column `{}` (not used)", display_name(h)));
                }
            }
        }
    }
    (cols, notes)
}

/// Parses CSV text (see the module notes).
pub fn parse_csv(text: &str) -> Result<Import, ImportError> {
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(guess_delimiter(text))
        .has_headers(true)
        .flexible(true)
        .from_reader(text.as_bytes());
    let headers = rdr
        .headers()
        .map_err(|e| ImportError::Malformed(format!("the first line can't be read: {e}")))?
        .clone();
    if headers.len() > MAX_COLUMNS {
        return Err(ImportError::Malformed(format!(
            "more than {MAX_COLUMNS} columns"
        )));
    }
    let (cols, unknown) = map_headers(headers.iter());
    if !cols.contains(&Some(Col::Host)) {
        return Err(ImportError::Malformed(
            "the first line must name the columns, with a host column (host, hostname or address)"
                .into(),
        ));
    }
    let mut out = Out::default();
    let mut rows = 0usize;
    for rec in rdr.records() {
        let rec = match rec {
            Ok(r) => r,
            Err(e) => {
                let line = e.position().map_or(0, |p| p.line());
                out.invalid("", format!("line {line}: {e}"));
                continue;
            }
        };
        let line = rec.position().map_or(0, |p| p.line());
        rows += 1;
        if rows > MAX_SESSIONS {
            out.invalid(
                "",
                format!("line {line}: more than {MAX_SESSIONS} rows; this one and the rest were not read"),
            );
            break;
        }
        if rec.iter().skip(cols.len()).any(|v| !v.trim().is_empty()) {
            out.note("values after the last named column");
        }
        let mut row = BTreeMap::new();
        for (c, v) in cols.iter().zip(rec.iter()) {
            if let Some(c) = c {
                row.entry(*c).or_insert_with(|| v.trim().to_string());
            }
        }
        out.row(&format!("line {line}"), &row);
    }
    Ok(out.finish(unknown))
}

/// Parses JSON text (see the module notes).
pub fn parse_json(text: &str) -> Result<Import, ImportError> {
    use serde_json::Value;
    let v: Value = serde_json::from_str(text)
        .map_err(|e| ImportError::Malformed(format!("the JSON can't be read: {e}")))?;
    let not_a_list = || {
        ImportError::Malformed(
            "expected a list of sessions, or an object with a \"sessions\" list".into(),
        )
    };
    let items = match v {
        Value::Array(a) => a,
        Value::Object(mut o) => match o.remove("sessions") {
            Some(Value::Array(a)) => a,
            _ => return Err(not_a_list()),
        },
        _ => return Err(not_a_list()),
    };
    let mut out = Out::default();
    let mut unknown = BTreeSet::new();
    for (i, item) in items.iter().enumerate() {
        let at = format!("entry {}", i + 1);
        if i >= MAX_SESSIONS {
            out.invalid(
                "",
                format!(
                    "{at}: more than {MAX_SESSIONS} entries; this one and the rest were not read"
                ),
            );
            break;
        }
        let Value::Object(map) = item else {
            out.invalid("", format!("{at}: not an object"));
            continue;
        };
        let mut row = BTreeMap::new();
        let mut bad = None;
        for (k, val) in map {
            let Some(c) = column(k) else {
                if unknown.len() < MAX_COLUMNS {
                    unknown.insert(display_name(k));
                }
                continue;
            };
            let s = match val {
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                Value::Null => continue,
                Value::Bool(_) | Value::Array(_) | Value::Object(_) => {
                    if bad.is_none() {
                        bad = Some(format!(
                            "{at}: `{}` must be text or a number",
                            display_name(k)
                        ));
                    }
                    continue;
                }
            };
            row.entry(c).or_insert_with(|| s.trim().to_string());
        }
        if let Some(why) = bad {
            let name = row_name(&row).to_string();
            out.invalid(&name, why);
            continue;
        }
        out.row(&at, &row);
    }
    let keys = unknown
        .into_iter()
        .map(|k| format!("key `{k}` (not used)"))
        .collect();
    Ok(out.finish(keys))
}

/// What names a row in the summary: its name, else its host.
fn row_name(row: &BTreeMap<Col, String>) -> &str {
    row.get(&Col::Name)
        .filter(|v| !v.is_empty())
        .or_else(|| row.get(&Col::Host))
        .map_or("", String::as_str)
}

#[derive(Default)]
struct Out {
    import: Import,
    /// Values read but not applied, with how many sessions had them.
    ignored: BTreeMap<&'static str, usize>,
}

impl Out {
    fn invalid(&mut self, name: &str, reason: String) {
        self.import.skipped.push(Skipped {
            name: display_name(name),
            kind: INVALID.to_string(),
            reason,
        });
    }

    fn note(&mut self, what: &'static str) {
        *self.ignored.entry(what).or_default() += 1;
    }

    /// One row: an entry, or an invalid row with its reason. A row with no value at all is left out.
    fn row(&mut self, at: &str, row: &BTreeMap<Col, String>) {
        if row.values().all(|v| v.is_empty()) {
            return;
        }
        if row.get(&Col::Password).is_some_and(|p| !p.is_empty()) {
            self.import.saved_passwords += 1;
        }
        match build(at, row) {
            Ok((e, ignored)) => {
                for w in ignored {
                    self.note(w);
                }
                self.import.entries.push(e);
            }
            Err(why) => {
                let name = row_name(row).to_string();
                self.invalid(&name, why);
            }
        }
    }

    fn finish(mut self, mut columns: Vec<String>) -> Import {
        for (w, n) in self.ignored {
            columns.push(format!("{w} ({n} {})", if n == 1 { "row" } else { "rows" }));
        }
        self.import.unsupported_fields = columns;
        self.import
    }
}

fn check_env(e: &str) -> Result<(), &'static str> {
    if e.chars().count() > MAX_ENV_LEN {
        Err("is longer than 12 characters")
    } else if !e
        .chars()
        .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))
    {
        Err("may hold only letters, digits, spaces, - _ and .")
    } else {
        Ok(())
    }
}

/// A row as a session, and the values it had that don't apply to its type; or why it can't be one.
fn build(at: &str, row: &BTreeMap<Col, String>) -> Result<(Entry, Vec<&'static str>), String> {
    for (c, v) in row {
        if v.len() > MAX_FIELD_BYTES {
            return Err(format!(
                "{at}: {} is longer than {MAX_FIELD_BYTES} bytes",
                c.key()
            ));
        }
    }
    let get = |c: Col| row.get(&c).map(String::as_str).filter(|v| !v.is_empty());
    let kind = match get(Col::Kind).map(str::to_ascii_lowercase).as_deref() {
        None | Some("ssh") => Kind::Ssh,
        Some("telnet") => Kind::Telnet,
        Some("mosh") => Kind::Mosh,
        Some("rdp") => Kind::Rdp,
        Some("vnc") => Kind::Vnc,
        Some(other) => {
            return Err(format!(
                "{at}: type `{}` isn't one of ssh, telnet, mosh, rdp, vnc",
                display_name(other)
            ));
        }
    };
    let host = get(Col::Host).unwrap_or("");
    check_host(host).map_err(|why| format!("{at}: host {why}"))?;
    let port = parse_port(get(Col::Port).unwrap_or("")).map_err(|e| format!("{at}: {e}"))?;
    let mut ignored = Vec::new();
    let user = match get(Col::User) {
        Some(u) => {
            check_user(u).map_err(|why| format!("{at}: user {why}"))?;
            if matches!(kind, Kind::Ssh | Kind::Mosh | Kind::Rdp) {
                Some(u.to_string())
            } else {
                ignored.push("user name on Telnet and VNC sessions");
                None
            }
        }
        None => None,
    };
    let name = get(Col::Name).unwrap_or(host);
    check_name(name).map_err(|why| format!("{at}: name {why}"))?;
    let mut folder = Vec::new();
    if let Some(f) = get(Col::Folder) {
        for part in f
            .split(['/', '\\'])
            .map(str::trim)
            .filter(|p| !p.is_empty())
        {
            folder.push(
                crate::validate_folder_name(part).map_err(|why| format!("{at}: folder: {why}"))?,
            );
        }
        if folder.len() > MAX_FOLDER_DEPTH {
            return Err(format!(
                "{at}: folder is deeper than {MAX_FOLDER_DEPTH} levels"
            ));
        }
    }
    let environment = match get(Col::Env) {
        Some(e) => {
            check_env(e).map_err(|why| format!("{at}: environment {why}"))?;
            Some(e.to_string())
        }
        None => None,
    };
    let notes = match get(Col::Notes) {
        Some(n) => {
            if n.chars()
                .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
            {
                return Err(format!("{at}: notes contain control characters"));
            }
            Some(n.replace("\r\n", "\n"))
        }
        None => None,
    };
    let jump = match get(Col::Jump) {
        Some(j) => {
            if j.len() > MAX_JUMP_LEN || j.starts_with('-') || j.chars().any(char::is_control) {
                return Err(format!(
                    "{at}: jump `{}` isn't a jump host list (user@host:port, …)",
                    display_name(j)
                ));
            }
            if kind == Kind::Ssh {
                Some(j.to_string())
            } else {
                ignored.push("jump host on sessions other than SSH");
                None
            }
        }
        None => None,
    };
    let identity_file = match get(Col::Key) {
        Some(k) => {
            if k.len() > MAX_KEY_LEN || k.chars().any(char::is_control) {
                return Err(format!("{at}: identity_file contains control characters"));
            }
            if matches!(kind, Kind::Ssh | Kind::Mosh) {
                Some(k.to_string())
            } else {
                ignored.push("private key on sessions other than SSH and Mosh");
                None
            }
        }
        None => None,
    };
    let port_text = port.map(|p| p.to_string()).unwrap_or_default();
    let id = stable_id(&[
        kind.name(),
        &folder.join("\u{1f}"),
        name,
        host,
        &port_text,
        user.as_deref().unwrap_or(""),
    ]);
    let entry = Entry {
        id,
        name: name.to_string(),
        folder,
        host: host.to_string(),
        user,
        port,
        jump,
        identity_file,
        environment,
        notes,
        kind,
        ..Default::default()
    };
    Ok((entry, ignored))
}

/// The same row gives the same id, so importing the same file again adds nothing.
fn stable_id(parts: &[&str]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for part in parts {
        for &b in part.as_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h ^= 0x1e;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("csv:{h:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reasons(i: &Import) -> Vec<String> {
        i.skipped.iter().map(|s| s.reason.clone()).collect()
    }

    /// Acceptance 1: columns found by name in any order, the separator taken from the first line, and every row that
    /// can't be a session listed with its line before anything is saved.
    #[test]
    fn csv_rows_become_sessions_and_bad_rows_are_listed_with_their_line() {
        let text = "Host Name;Name;Port;User;Folder;Type;Password;Notes;Colour\n\
                    192.0.2.1;core-sw;2222;ops;DC/Core;ssh;hunter2;\"first; part\nsecond\";red\n\
                    ;no-host;;;;;;;\n\
                    192.0.2.3;fw;99999;;;;;;\n\
                    192.0.2.4;odd;;;;ftp;;;\n\
                    192.0.2.5;tn;;root;;Telnet;;;\n";
        let i = parse_bytes(text.as_bytes()).expect("parses");
        assert_eq!(i.entries.len(), 2, "{:?}", reasons(&i));
        let e = &i.entries[0];
        assert_eq!(
            (e.name.as_str(), e.host.as_str(), e.port, e.user.as_deref()),
            ("core-sw", "192.0.2.1", Some(2222), Some("ops"))
        );
        assert_eq!(e.folder, vec!["DC".to_string(), "Core".to_string()]);
        assert_eq!(e.kind, Kind::Ssh);
        assert_eq!(e.notes.as_deref(), Some("first; part\nsecond"));
        let t = &i.entries[1];
        assert_eq!((t.kind, t.user.as_deref()), (Kind::Telnet, None));
        let r = reasons(&i);
        assert_eq!(r.len(), 3, "{r:?}");
        assert!(r[0].starts_with("line 4: host is empty"), "{r:?}");
        assert!(r[1].starts_with("line 5: port"), "{r:?}");
        assert!(r[2].starts_with("line 6: type `ftp`"), "{r:?}");
        assert!(i.skipped.iter().all(|s| s.kind == INVALID));
        assert_eq!(i.saved_passwords, 1);
        assert!(
            i.unsupported_fields
                .contains(&"column `Colour` (not used)".to_string()),
            "{:?}",
            i.unsupported_fields
        );
        assert!(
            i.unsupported_fields
                .contains(&"user name on Telnet and VNC sessions (1 row)".to_string()),
            "{:?}",
            i.unsupported_fields
        );
        // Passwords are counted, never kept.
        for e in &i.entries {
            let toml = toml::to_string(e).expect("write");
            assert!(!toml.contains("hunter2"), "{toml}");
        }
        // The same file again gives the same ids (a second import adds nothing).
        let again = parse_bytes(text.as_bytes()).expect("parses");
        let ids = |i: &Import| i.entries.iter().map(|e| e.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&i), ids(&again));
    }

    #[test]
    fn the_separator_is_taken_from_the_first_line() {
        assert_eq!(guess_delimiter("host,name\n"), b',');
        assert_eq!(guess_delimiter("host;name;port\n"), b';');
        assert_eq!(guess_delimiter("host\tname\n"), b'\t');
        assert_eq!(
            guess_delimiter("\"a;b\",host\n"),
            b',',
            "inside quotes it doesn't count"
        );
        assert_eq!(guess_delimiter("host\n"), b',');
        let i = parse_bytes(b"\xef\xbb\xbfhostname\tlogin\n192.0.2.9\tadmin\n").expect("tabs");
        assert_eq!(i.entries[0].user.as_deref(), Some("admin"));
    }

    #[test]
    fn json_lists_and_sessions_objects_are_read() {
        let list = br#"[{"host": "192.0.2.1", "port": 22, "name": "a", "env": "prod"},
                        {"host": "192.0.2.2", "folder": ["x"]},
                        "not an object",
                        {"hostname": "192.0.2.3", "type": "rdp", "user": "admin", "extra": 1}]"#;
        let i = parse_bytes(list).expect("parses");
        assert_eq!(i.entries.len(), 2);
        assert_eq!(i.entries[0].port, Some(22));
        assert_eq!(i.entries[0].environment.as_deref(), Some("prod"));
        assert_eq!(i.entries[1].kind, Kind::Rdp);
        assert_eq!(i.entries[1].user.as_deref(), Some("admin"));
        assert_eq!(
            reasons(&i),
            vec![
                "entry 2: `folder` must be text or a number".to_string(),
                "entry 3: not an object".to_string(),
            ]
        );
        assert_eq!(
            i.unsupported_fields,
            vec!["key `extra` (not used)".to_string()]
        );
        let wrapped = br#"{"sessions": [{"address": "192.0.2.7"}]}"#;
        assert_eq!(
            parse_bytes(wrapped).expect("parses").entries[0].name,
            "192.0.2.7"
        );
        assert!(matches!(
            parse_bytes(br#"{"hosts": []}"#),
            Err(ImportError::Malformed(_))
        ));
    }

    /// REG-025: hostile files are refused or their rows marked invalid, never a crash, and memory stays bounded.
    #[test]
    fn hostile_inputs_are_refused_without_a_crash() {
        assert!(matches!(
            parse_bytes(b"host\n\xff\xfe192.0.2.1\n"),
            Err(ImportError::Malformed(m)) if m.contains("UTF-8")
        ));
        let deep = "[".repeat(100_000);
        assert!(matches!(
            parse_bytes(deep.as_bytes()),
            Err(ImportError::Malformed(_))
        ));
        let huge = format!("host,name\n192.0.2.1,{}\n", "x".repeat(MAX_FIELD_BYTES + 1));
        let i = parse_bytes(huge.as_bytes()).expect("parses");
        assert!(i.entries.is_empty());
        assert!(reasons(&i)[0].contains("longer than"), "{:?}", reasons(&i));
        let big = vec![b'a'; MAX_FILE_BYTES + 1];
        assert!(matches!(parse_bytes(&big), Err(ImportError::TooLarge(_))));
        let many: String = (0..=MAX_COLUMNS).map(|i| format!("c{i},")).collect();
        assert!(matches!(
            parse_bytes(format!("host,{many}\n").as_bytes()),
            Err(ImportError::Malformed(_))
        ));
        assert!(matches!(
            parse_bytes(b"name,port\nx,22\n"),
            Err(ImportError::Malformed(m)) if m.contains("host column")
        ));
        assert!(matches!(
            parse_bytes(b"  \n"),
            Err(ImportError::Malformed(_))
        ));
        let opt = parse_bytes(b"host,user\n-oProxyCommand=x,ops\n192.0.2.1,-l\n").expect("parses");
        assert!(opt.entries.is_empty());
        assert_eq!(opt.skipped.len(), 2);
    }
}
