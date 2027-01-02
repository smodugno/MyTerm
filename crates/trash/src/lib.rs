//! A bounded local trash for deleted MyTerm objects (SESS-119).
//!
//! Every entry keeps the object's stable UUID and its serialized payload (a session or tunnel, or a folder
//! path), plus the path it lived in. The trash is a single JSON file beside the store it belongs to, holds at
//! [`DEFAULT_MAX_ITEMS`] entries or [`DEFAULT_RETENTION_DAYS`] days, whichever comes first, and is written
//! atomically. Restoring puts the object back with its UUID (so favorites and workspace links come back);
//! credentials stay references only, because the payload never contains a secret.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Default retention in days.
pub const DEFAULT_RETENTION_DAYS: u64 = 30;
/// Default maximum number of entries.
pub const DEFAULT_MAX_ITEMS: usize = 200;

/// What was deleted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A saved session.
    Session,
    /// A folder (with the sessions and folders inside).
    Folder,
    /// A session template (templates arrive with SESS-117; the trash already accepts them).
    Template,
    /// A saved tunnel.
    Tunnel,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Session => "session",
            Kind::Folder => "folder",
            Kind::Template => "template",
            Kind::Tunnel => "tunnel",
        }
    }
}

/// One deleted object. `id` is the object's stable UUID; `parent` is the folder path it lived in (empty at
/// the root); `children` are the UUIDs of objects deleted together with a folder (restored with it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    /// Deletion time as Unix seconds (UTC).
    pub deleted_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<String>,
    /// The object as it was, without secrets (sessions reference credentials by id, tunnels carry none).
    pub payload: serde_json::Value,
}

/// The trash file and its policy.
#[derive(Debug, Clone)]
pub struct Trash {
    path: PathBuf,
    entries: Vec<Entry>,
    max_items: usize,
    retention_days: u64,
    /// True when the file couldn't be read and was moved aside, so nothing was silently lost.
    pub quarantined: bool,
}

/// The trash of the store at `path` (`<dir>/trash.json`), with the default policy.
pub fn open(path: impl Into<PathBuf>) -> Trash {
    Trash::load_policy(path.into(), DEFAULT_MAX_ITEMS, DEFAULT_RETENTION_DAYS)
}

/// The trash with an explicit policy (tests and callers that need a different bound).
pub fn open_limited(path: impl Into<PathBuf>, max_items: usize, retention_days: u64) -> Trash {
    Trash::load_policy(path.into(), max_items, retention_days)
}

impl Trash {
    fn load_policy(path: PathBuf, max_items: usize, retention_days: u64) -> Trash {
        let mut trash = Trash {
            path,
            entries: Vec::new(),
            max_items,
            retention_days,
            quarantined: false,
        };
        let Ok(bytes) = std::fs::read(&trash.path) else {
            return trash;
        };
        match serde_json::from_slice::<Vec<Entry>>(&bytes) {
            Ok(mut entries) => {
                entries.sort_by_key(|a| std::cmp::Reverse(a.deleted_at));
                let now = now_unix();
                let before = entries.len();
                entries.retain(|e| {
                    now.saturating_sub(e.deleted_at) < retention_days.saturating_mul(86_400)
                });
                if entries.len() != before {
                    let _ = trash.save(&entries);
                }
                trash.entries = entries;
            }
            Err(_) => {
                // Keep the unreadable file beside it instead of overwriting it, and start empty.
                let stamp = now_unix();
                let mut quarantined = trash.path.clone();
                quarantined.set_extension(format!("corrupt-{stamp}"));
                let _ = std::fs::rename(&trash.path, quarantined);
                trash.quarantined = true;
            }
        }
        trash
    }

    fn save(&self, entries: &[Entry]) -> std::io::Result<()> {
        let bytes = serde_json::to_vec_pretty(entries)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        myterm_paths::store::write_atomic(&self.path, &bytes, false)
    }

    fn prune(entries: &mut Vec<Entry>, max_items: usize, retention_days: u64, now: u64) {
        let keep = retention_days.saturating_mul(86_400);
        let keep_ids: std::collections::HashSet<String> = {
            let candidates: Vec<(usize, &Entry)> = entries
                .iter()
                .enumerate()
                .filter(|(_, e)| now.saturating_sub(e.deleted_at) < keep)
                .collect();
            let mut candidates = candidates;
            candidates.sort_by(|a, b| {
                b.1.deleted_at
                    .cmp(&a.1.deleted_at)
                    .then_with(|| b.0.cmp(&a.0))
            });
            candidates
                .into_iter()
                .take(max_items)
                .map(|(_, e)| e.id.clone())
                .collect()
        };
        entries.retain(|e| keep_ids.contains(&e.id));
    }

    /// Newest first, with later insertions first when deletion timestamps tie (so a same-second
    /// burst still keeps the newest objects). The storage order is insertion order; only the
    /// view is sorted.
    fn newest_first(entries: &[Entry]) -> Vec<Entry> {
        let mut indexed: Vec<(usize, &Entry)> = entries.iter().enumerate().collect();
        indexed.sort_by(|a, b| {
            b.1.deleted_at
                .cmp(&a.1.deleted_at)
                .then_with(|| b.0.cmp(&a.0))
        });
        indexed.into_iter().map(|(_, e)| (*e).clone()).collect()
    }

    /// Appends an entry and trims the trash to its bounds. Returns the entry that was added.
    pub fn add(&mut self, entry: Entry) -> Result<(), Error> {
        let mut entries = self.entries.clone();
        entries.retain(|e| e.id != entry.id);
        entries.push(entry);
        let now = now_unix();
        Self::prune(&mut entries, self.max_items, self.retention_days, now);
        match self.save(&entries) {
            Ok(()) => {
                self.entries = entries;
                Ok(())
            }
            Err(e) => Err(Error::Io(e)),
        }
    }

    /// Takes an entry out of the trash (after restoring it). `None` when the id isn't there.
    pub fn remove(&mut self, id: &str) -> Option<Entry> {
        let pos = self.entries.iter().position(|e| e.id == id)?;
        let entry = self.entries.remove(pos);
        self.save(&self.entries).ok()?;
        Some(entry)
    }

    /// The entry with this UUID, if it is still in the trash.
    pub fn find(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// Drops entries older than the retention (the count bound is applied by [`Trash::add`]); returns how many.
    pub fn purge(&mut self, now: u64) -> usize {
        let before = self.entries.len();
        Self::prune(&mut self.entries, self.max_items, self.retention_days, now);
        if self.entries.len() != before {
            let _ = self.save(&self.entries);
        }
        before - self.entries.len()
    }

    /// The entries, newest first (a copy, so callers can sort or filter freely).
    pub fn entries(&self) -> Vec<Entry> {
        Self::newest_first(&self.entries)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The trash path beside a store file (`sessions.toml` → `trash.json` in the same directory).
    pub fn path_for(store: &Path) -> PathBuf {
        store
            .parent()
            .map(|d| d.join("trash.json"))
            .unwrap_or_else(|| PathBuf::from("trash.json"))
    }
}

/// Current Unix time (seconds).
pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// An error from the trash.
#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(e) => write!(f, "trash: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, minutes_ago: u64) -> Entry {
        Entry {
            id: id.to_string(),
            kind: Kind::Session,
            name: format!("session-{id}"),
            deleted_at: now_unix().saturating_sub(minutes_ago * 60),
            parent: Some(vec!["Servers".to_string()]),
            children: Vec::new(),
            payload: serde_json::json!({"id": id, "name": format!("session-{id}")}),
        }
    }

    fn temp_trash(tag: &str) -> (PathBuf, Trash) {
        let dir = std::env::temp_dir().join(format!("myterm-trash-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("trash.json");
        (path.clone(), open_limited(path, 5, 30))
    }

    #[test]
    fn add_keeps_the_newest_and_bounds_the_count() {
        let (path, mut trash) = temp_trash("count");
        for i in 0..10 {
            trash.add(entry(&format!("s{i}"), 0)).unwrap();
        }
        assert_eq!(trash.len(), 5);
        assert_eq!(trash.entries()[0].id, "s9");
        assert_eq!(trash.entries()[4].id, "s5");
        let reloaded = open(&path);
        assert_eq!(reloaded.len(), 5);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn add_drops_entries_past_the_retention() {
        let (path, mut trash) = temp_trash("age");
        let old = Entry {
            deleted_at: now_unix().saturating_sub(31 * 86_400),
            ..entry("old", 0)
        };
        trash.add(old).unwrap();
        trash.add(entry("new", 0)).unwrap();
        assert_eq!(trash.len(), 1);
        assert_eq!(trash.entries()[0].id, "new");
        assert!(!open(&path).is_empty());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn remove_returns_the_entry_and_saves() {
        let (path, mut trash) = temp_trash("remove");
        trash.add(entry("a", 0)).unwrap();
        trash.add(entry("b", 0)).unwrap();
        let removed = trash.remove("a").expect("a");
        assert_eq!(removed.id, "a");
        assert_eq!(trash.len(), 1);
        assert_eq!(open(&path).len(), 1);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn purge_removes_only_expired_entries() {
        let (_path, mut trash) = temp_trash("purge");
        let old = Entry {
            deleted_at: now_unix().saturating_sub(40 * 86_400),
            ..entry("old", 0)
        };
        trash.add(entry("new", 0)).unwrap();
        // Seed directly: `add` prunes expired entries on insertion, so it would not
        // leave an old entry for `purge` to remove.
        trash.entries.push(old);
        let removed = trash.purge(now_unix());
        assert_eq!(removed, 1);
        assert_eq!(trash.len(), 1);
        assert_eq!(trash.entries()[0].id, "new");
    }

    #[test]
    fn a_corrupt_file_is_quarantined_not_lost() {
        let dir = std::env::temp_dir().join(format!("myterm-trash-corrupt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("trash.json");
        std::fs::write(&path, b"{ not json").unwrap();
        let trash = open(&path);
        assert!(trash.is_empty());
        assert!(trash.quarantined);
        assert!(!path.exists());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn entries_round_trip_through_the_file() {
        let (path, mut trash) = temp_trash("roundtrip");
        let mut e = entry("x", 0);
        e.parent = None;
        e.children = vec!["child".to_string()];
        trash.add(e.clone()).unwrap();
        let reloaded = open(&path);
        assert_eq!(reloaded.find("x").unwrap(), &e);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
