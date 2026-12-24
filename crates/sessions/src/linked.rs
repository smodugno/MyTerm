//! Linked TOML folders (UI_SPEC §7): the files are the truth.
//!
//! - Edits are surgical (`toml_edit`): one field changes, everything else — comments, key order,
//!   unknown keys — is byte-for-byte untouched, and the write is temp + rename.
//! - Inline secrets are scanned and ignored (never used, never written).
//! - Per-user overrides (username, key) live in SQLite keyed by the session id, so the shared
//!   file's bytes never change.
//! - Export/import is a lossless TOML tree and "convert folder to linked" keeps every session.

use std::path::{Path, PathBuf};

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use toml_edit::{DocumentMut, Item, Table, Value};

use crate::{Entry, Error, File, State, parse_file};

/// Keys that never enter the store and are never written back.
pub const SECRET_KEYS: &[&str] = &[
    "password",
    "passphrase",
    "private_key",
    "private_key_path",
    "secret",
    "token",
    "access_token",
];

/// A secret key found in a linked file, with the session it belongs to (the value is never kept).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretFinding {
    pub key: String,
    pub session: Option<String>,
}

/// A single field of a session being updated losslessly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValue {
    String(String),
    Int(u64),
    Bool(bool),
    List(Vec<String>),
}

/// Result of reading a linked file leniently: the sessions without any inline secret, and the
/// secrets that were ignored.
#[derive(Debug, Default, Clone)]
pub struct LoadedSessions {
    pub entries: Vec<Entry>,
    pub secrets: Vec<SecretFinding>,
}

/// What a watched location supports: live OS events, or refresh only (network shares).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchMode {
    Live,
    RefreshOnly,
}

/// Shown for network shares, where only a manual refresh sees external edits.
pub const REFRESH_ONLY_MESSAGE: &str = "changes detected on refresh only";

/// UNC paths (`\\server\share`) and remote shares are refresh-only; local folders are live.
pub fn watch_mode(path: &Path) -> WatchMode {
    let s = path.to_string_lossy();
    // UNC paths (\server\share or //server/share) are refresh-only: the OS cannot deliver
    // file-change events for remote shares, so the caller must poll or refresh manually.
    if s.starts_with("\\\\") || s.starts_with("//") {
        return WatchMode::RefreshOnly;
    }
    // On Windows, a drive-letter path (C:\, Z:\) may be a mapped network drive. We cannot
    // reliably distinguish a local drive from a mapped drive without OS-specific APIs, so we
    // treat it as Live (best effort). The caller should treat mapped-drive behavior as
    // "refresh only" if it knows the drive is remote.
    WatchMode::Live
}

fn is_secret_key(key: &str) -> bool {
    SECRET_KEYS.iter().any(|k| k.eq_ignore_ascii_case(key))
}

fn session_id(table: &Table) -> Option<String> {
    table
        .get("id")
        .and_then(Item::as_value)
        .and_then(Value::as_str)
        .map(str::to_string)
}

/// Collects (and optionally removes) secret keys from every `[[session]]` table. Returns the
/// findings; when `remove` is true the keys are taken out of the document so they can never be
/// parsed or written.
pub fn scan_sessions(doc: &mut DocumentMut, remove: bool) -> Vec<SecretFinding> {
    let mut out = Vec::new();
    let Some(sessions) = doc
        .get_mut("session")
        .and_then(Item::as_array_of_tables_mut)
    else {
        return out;
    };
    for table in sessions.iter_mut() {
        let id = session_id(table);
        let keys: Vec<String> = table
            .iter()
            .map(|(k, _)| k.to_string())
            .filter(|k| is_secret_key(k))
            .collect();
        for key in keys {
            if remove {
                table.remove(&key);
            }
            out.push(SecretFinding {
                key,
                session: id.clone(),
            });
        }
    }
    out
}

/// Scans a linked file's sessions for inline secrets without changing it.
pub fn scan_secrets(text: &str) -> Result<Vec<SecretFinding>, Error> {
    let mut doc: DocumentMut = text
        .parse::<DocumentMut>()
        .map_err(|e| Error::Parse(PathBuf::from("<linked>"), e.to_string()))?;
    Ok(scan_sessions(&mut doc, false))
}

/// Reads a linked file, dropping any inline secret (it is ignored, never used or stored).
pub fn load_lenient(path: &Path) -> Result<LoadedSessions, Error> {
    let bytes = std::fs::read(path).map_err(|e| Error::Io(path.to_path_buf(), e))?;
    let text =
        std::str::from_utf8(&bytes).map_err(|e| Error::Parse(path.to_path_buf(), e.to_string()))?;
    let mut doc: DocumentMut = text
        .parse::<DocumentMut>()
        .map_err(|e| Error::Parse(path.to_path_buf(), e.to_string()))?;
    let secrets = scan_sessions(&mut doc, true);
    let cleaned = doc.to_string();
    let file: File = parse_file(path, cleaned.as_bytes())?;
    let state: State = super::file_state(file);
    Ok(LoadedSessions {
        entries: state.entries,
        secrets,
    })
}

/// Refuses to write a document that would put a secret into a file.
pub fn assert_no_secrets(text: &str) -> Result<(), String> {
    let findings = scan_secrets(text).map_err(|e| e.to_string())?;
    if findings.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "refusing to save: inline secret(s) {} would be written to a file",
            findings
                .iter()
                .map(|f| f.key.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ))
    }
}

/// Sets one string key in a session table, keeping its position.
pub fn set_string(table: &mut Table, key: &str, value: &str) {
    table.insert(key, toml_edit::value(value));
}

/// Sets one integer key.
pub fn set_u64(table: &mut Table, key: &str, value: u64) {
    table.insert(key, toml_edit::value(value as i64));
}

/// Sets one boolean key.
pub fn set_bool(table: &mut Table, key: &str, value: bool) {
    table.insert(key, toml_edit::value(value));
}

/// Sets one string array key (e.g. `folder`), replacing any value.
pub fn set_string_list(table: &mut Table, key: &str, values: Vec<String>) {
    let mut arr = toml_edit::Array::new();
    for v in values {
        arr.push(v.as_str());
    }
    table.insert(key, toml_edit::value(toml_edit::Value::Array(arr)));
}

/// Removes one key from a session table.
pub fn remove_key(table: &mut Table, key: &str) {
    table.remove(key);
}

/// Applies `f` to the `[[session]]` table with `id`, writing the file atomically (temp + rename,
/// previous kept as `.bak`). Every other byte — comments, key order, unknown keys — is preserved.
/// Inline secrets are stripped before writing and reported. Returns the secrets that were dropped.
pub fn edit_session(
    path: &Path,
    id: &str,
    f: impl FnOnce(&mut Table) -> Result<(), String>,
) -> Result<Vec<SecretFinding>, Error> {
    let bytes = std::fs::read(path).map_err(|e| Error::Io(path.to_path_buf(), e))?;
    let text =
        std::str::from_utf8(&bytes).map_err(|e| Error::Parse(path.to_path_buf(), e.to_string()))?;
    let mut doc: DocumentMut = text
        .parse::<DocumentMut>()
        .map_err(|e| Error::Parse(path.to_path_buf(), e.to_string()))?;
    let secrets = scan_sessions(&mut doc, true);
    let sessions = doc
        .get_mut("session")
        .and_then(Item::as_array_of_tables_mut)
        .ok_or_else(|| Error::Invalid("the file has no [[session]] tables".into()))?;
    let table = sessions
        .iter_mut()
        .find(|t| session_id(t).as_deref() == Some(id))
        .ok_or_else(|| Error::Invalid(format!("no session with id \"{id}\"")))?;
    f(table).map_err(Error::Invalid)?;
    let out = doc.to_string();
    myterm_paths::store::write_atomic(path, out.as_bytes(), true)
        .map_err(|e| Error::Io(path.to_path_buf(), e))?;
    Ok(secrets)
}

/// Reserved Windows device names (case-insensitive, with or without extension).
const RESERVED_WINDOWS_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Maximum nesting depth for the import tree (defense against deep-directory attacks).
const IMPORT_MAX_DEPTH: usize = 32;
/// Maximum number of entries to import from a tree (defense against zip-bomb style imports).
const IMPORT_MAX_ENTRIES: usize = 10_000;

/// Validates a path component (folder name or session id) for use in `export_tree`: rejects
/// empty, `.`, `..`, path separators, control characters, drive prefixes (`C:`), and reserved
/// Windows names (CON, PRN, AUX, NUL, COM1-9, LPT1-9).
fn validate_export_component(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("empty path component".into());
    }
    if name == "." || name == ".." {
        return Err(format!("reserved path component {name:?}"));
    }
    if name.contains('/') || name.contains('\\') {
        return Err(format!("path separator in {name:?}"));
    }
    if name.chars().any(char::is_control) {
        return Err(format!("control character in {name:?}"));
    }
    if name.len() >= 2 && name.as_bytes()[1] == b':' && name.as_bytes()[0].is_ascii_alphabetic() {
        return Err(format!("drive prefix in {name:?}"));
    }
    let base = name.split('.').next().unwrap_or(name).to_uppercase();
    if RESERVED_WINDOWS_NAMES.iter().any(|&r| r == base) {
        return Err(format!("reserved Windows name {name:?}"));
    }
    Ok(())
}

/// Exports `entries` to a TOML tree: one file per session, mirroring the folder path, keeping the
/// id. Returns the written paths.
pub fn export_tree(dir: &Path, entries: &[Entry]) -> Result<Vec<PathBuf>, Error> {
    std::fs::create_dir_all(dir).map_err(|e| Error::Io(dir.to_path_buf(), e))?;
    let mut written = Vec::new();
    for entry in entries {
        // Validate every folder part and the id before writing anything.
        for part in &entry.folder {
            validate_export_component(part).map_err(Error::Invalid)?;
        }
        validate_export_component(&entry.id).map_err(Error::Invalid)?;
        let mut target = dir.to_path_buf();
        for part in &entry.folder {
            target.push(part);
        }
        std::fs::create_dir_all(&target).map_err(|e| Error::Io(target.clone(), e))?;
        let id = entry.id.clone();
        target.push(format!("{id}.toml"));
        let state = State {
            entries: vec![entry.clone()],
            folders: Vec::new(),
            folder_records: Vec::new(),
        };
        let text = super::file_text(&state).map_err(|e| Error::Parse(dir.to_path_buf(), e))?;
        assert_no_secrets(&text).map_err(Error::Invalid)?;
        myterm_paths::store::write_atomic(&target, text.as_bytes(), true)
            .map_err(|e| Error::Io(target.clone(), e))?;
        written.push(target);
    }
    Ok(written)
}

fn collect_toml(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), Error> {
    collect_toml_recursive(dir, out, 0)
}

fn collect_toml_recursive(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) -> Result<(), Error> {
    if depth > IMPORT_MAX_DEPTH {
        return Err(Error::Invalid(format!(
            "import tree too deep at {}",
            dir.display()
        )));
    }
    if out.len() >= IMPORT_MAX_ENTRIES {
        return Err(Error::Invalid("import tree has too many entries".into()));
    }
    let read = std::fs::read_dir(dir).map_err(|e| Error::Io(dir.to_path_buf(), e))?;
    for entry in read {
        let entry = entry.map_err(|e| Error::Io(dir.to_path_buf(), e))?;
        let path = entry.path();
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            collect_toml_recursive(&path, out, depth + 1)?;
        } else if ft.is_file() && path.extension().is_some_and(|e| e == "toml") {
            if out.len() >= IMPORT_MAX_ENTRIES {
                return Err(Error::Invalid("import tree has too many entries".into()));
            }
            out.push(path);
        }
    }
    Ok(())
}

/// Imports a TOML tree exported by [`export_tree`]: one file per session, ids kept, duplicate ids
/// and malformed files refused (REG-025). Order follows the tree, ids are preserved.
pub fn import_tree(dir: &Path) -> Result<Vec<Entry>, Error> {
    let mut files = Vec::new();
    collect_toml(dir, &mut files)?;
    let mut entries = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for path in files {
        let loaded = load_lenient(&path)?;
        for entry in loaded.entries {
            if entry.id.is_empty() {
                return Err(Error::Invalid(
                    "a session in the export tree has no id".into(),
                ));
            }
            if !seen.insert(entry.id.clone()) {
                return Err(Error::Invalid(format!(
                    "the export tree holds two sessions with id \"{}\"",
                    entry.id
                )));
            }
            entries.push(entry);
        }
    }
    Ok(entries)
}

/// Per-user local overrides, keyed by the stable session id, stored in SQLite.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Override {
    pub username: Option<String>,
    pub key: Option<String>,
}

impl Override {
    pub fn is_empty(&self) -> bool {
        self.username.is_none() && self.key.is_none()
    }

    /// Shown in the UI for an override that is only on this machine.
    pub fn label(&self) -> Option<&'static str> {
        if self.is_empty() {
            None
        } else {
            Some("local override")
        }
    }
}

/// SQLite table of overrides: `id TEXT PRIMARY KEY, username TEXT, key TEXT`.
pub struct Overrides {
    conn: rusqlite::Connection,
}

impl Overrides {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if path.exists() {
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
                    .map_err(|e| e.to_string())?;
            }
        }
        let conn = rusqlite::Connection::open(path).map_err(|e| e.to_string())?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS overrides (id TEXT PRIMARY KEY, username TEXT, key TEXT);
             CREATE TABLE IF NOT EXISTS schema_version (version INTEGER PRIMARY KEY);
             INSERT OR REPLACE INTO schema_version (version) VALUES (1);",
        )
        .map_err(|e| e.to_string())?;
        Ok(Self { conn })
    }

    pub fn set(
        &mut self,
        id: &str,
        username: Option<&str>,
        key: Option<&str>,
    ) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT INTO overrides (id, username, key) VALUES (?1, ?2, ?3)
                 ON CONFLICT(id) DO UPDATE SET username = excluded.username, key = excluded.key",
                rusqlite::params![id, username, key],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get(&self, id: &str) -> Result<Option<Override>, String> {
        match self.conn.query_row(
            "SELECT username, key FROM overrides WHERE id = ?1",
            rusqlite::params![id],
            |r| {
                Ok(Override {
                    username: r.get(0)?,
                    key: r.get(1)?,
                })
            },
        ) {
            Ok(o) if !o.is_empty() => Ok(Some(o)),
            Ok(_) => Ok(None),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn remove(&mut self, id: &str) -> Result<bool, String> {
        let n = self
            .conn
            .execute("DELETE FROM overrides WHERE id = ?1", rusqlite::params![id])
            .map_err(|e| e.to_string())?;
        Ok(n > 0)
    }

    pub fn all(&self) -> Result<Vec<(String, Override)>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, username, key FROM overrides ORDER BY id")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    Override {
                        username: r.get(1).ok(),
                        key: r.get(2).ok(),
                    },
                ))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            let (id, o) = row.map_err(|e| e.to_string())?;
            if !o.is_empty() {
                out.push((id, o));
            }
        }
        Ok(out)
    }
}

/// Applies an override to a copy of `entry`; returns the effective entry and whether it is local.
pub fn effective(entry: &Entry, override_: Option<&Override>) -> (Entry, bool) {
    let Some(o) = override_ else {
        return (entry.clone(), false);
    };
    let mut e = entry.clone();
    if let Some(u) = &o.username {
        e.user = Some(u.clone());
    }
    if let Some(k) = &o.key {
        e.identity_file = Some(k.clone());
    }
    (e, !o.is_empty())
}

/// Exports every session in `folder` (and its sub-folders) to a linked tree, keeping every
/// session (id, fields, folder). Returns the exported ids.
pub fn convert_folder_to_linked(
    entries: &[Entry],
    folder: &[String],
    out: &Path,
) -> Result<Vec<String>, Error> {
    let selected: Vec<Entry> = entries
        .iter()
        .filter(|e| e.folder.len() >= folder.len() && e.folder[..folder.len()] == folder[..])
        .cloned()
        .collect();
    let written = export_tree(out, &selected)?;
    Ok(written
        .into_iter()
        .filter_map(|p| p.file_stem().and_then(|s| s.to_str()).map(str::to_string))
        .collect())
}
/// A watched location. Network shares are refresh-only (no OS watcher).
pub struct FolderWatcher {
    _watcher: Option<RecommendedWatcher>,
    rx: std::sync::mpsc::Receiver<notify::Result<Event>>,
    pub mode: WatchMode,
}

impl FolderWatcher {
    pub fn drain(&self) -> Vec<Event> {
        let mut out = Vec::new();
        while let Ok(Ok(e)) = self.rx.try_recv() {
            out.push(e);
        }
        out
    }

    pub fn recv_timeout(
        &self,
        d: std::time::Duration,
    ) -> Result<Result<Event, notify::Error>, std::sync::mpsc::RecvTimeoutError> {
        self.rx.recv_timeout(d)
    }
}

/// Watches a local folder for OS file events. Network shares are refresh-only and return an
/// empty watcher (`mode == RefreshOnly`) so the caller refreshes manually.
pub fn watch_folder(path: &Path) -> Result<FolderWatcher, Error> {
    let mode = watch_mode(path);
    if mode == WatchMode::RefreshOnly {
        let (_tx, rx) = std::sync::mpsc::channel();
        return Ok(FolderWatcher {
            _watcher: None,
            rx,
            mode,
        });
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = notify::recommended_watcher(move |res| {
        let _ = tx.send(res);
    })
    .map_err(|e| Error::Io(path.to_path_buf(), std::io::Error::other(e.to_string())))?;
    watcher
        .watch(path, RecursiveMode::Recursive)
        .map_err(|e| Error::Io(path.to_path_buf(), std::io::Error::other(e.to_string())))?;
    Ok(FolderWatcher {
        _watcher: Some(watcher),
        rx,
        mode,
    })
}
