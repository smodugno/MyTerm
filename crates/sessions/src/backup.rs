//! A MyTerm backup of the saved sessions (SESS-007): one TOML file with the sessions, every folder (empty ones
//! too) and the custom environment labels, exactly as they are: the same ids, settings and tags, so restoring it on
//! another computer, or on a clean profile, gives back the same sessions.
//!
//! - The file is `sessions.toml`'s own format plus the labels of `environments.toml` and a `myterm_backup` marker.
//! - **No secrets** (REG-032): sessions hold only the id of a named credential; the secret stays in the OS keychain
//!   and is not in the backup. On another computer such sessions ask for the password until the credential exists.
//! - **Restore replaces** `sessions.toml` and `environments.toml`. Each file as it is now is kept beside it as
//!   `<name>.before-restore-<UTC time>`, never deleted (REG-013: every write is atomic, so an interrupted restore
//!   leaves the previous file in place). Labels go first, so restored sessions never meet a missing production-like
//!   label; if the sessions can't be written the previous labels are put back.
//! - **Untrusted input** (REG-025): over [`MAX_BACKUP_BYTES`], not UTF-8, not a MyTerm backup, from a newer MyTerm,
//!   an invalid label, an empty or repeated session id or more than [`MAX_SESSIONS`] sessions: refused whole.

use crate::env_labels::{EnvLabel, EnvLabels};
use crate::{Entry, FILE_VERSION, FolderRecord, Store};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Largest backup read.
pub const MAX_BACKUP_BYTES: usize = 16 * 1024 * 1024;
/// Most sessions in a backup.
pub const MAX_SESSIONS: usize = 100_000;
/// The backup format this build writes and reads.
const BACKUP_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BackupFile {
    #[serde(default)]
    myterm_backup: Option<u32>,
    /// The sessions file format of the sessions in it.
    #[serde(default)]
    version: u32,
    #[serde(default, rename = "label", skip_serializing_if = "Vec::is_empty")]
    labels: Vec<EnvLabel>,
    #[serde(default, rename = "folder", skip_serializing_if = "Vec::is_empty")]
    folders: Vec<FolderRecord>,
    #[serde(default, rename = "session")]
    sessions: Vec<Entry>,
}

/// A backup read and checked: what a restore writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backup {
    pub entries: Vec<Entry>,
    /// Explicit folders, sorted and unique (empty folders included).
    pub folders: Vec<Vec<String>>,
    /// The folder specs (including their highlight rules), as stored.
    pub folder_records: Vec<FolderRecord>,
    pub labels: EnvLabels,
}

/// What [`restore`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restored {
    /// The files as they were before, kept beside them (`<name>.before-restore-<UTC time>`).
    pub kept: Vec<PathBuf>,
}

/// The backup text of `store` (its sessions and explicit folders) and `labels`.
pub fn export_text(store: &Store, labels: &EnvLabels) -> Result<String, String> {
    let file = BackupFile {
        myterm_backup: Some(BACKUP_VERSION),
        version: FILE_VERSION,
        labels: labels.labels().to_vec(),
        folders: store.folder_records.clone(),
        sessions: store.entries.clone(),
    };
    let text = toml::to_string_pretty(&file).map_err(|e| e.to_string())?;
    let header = "# MyTerm backup: saved sessions, folders and environment labels. No passwords or keys: \
                  credentials stay in the system's credential store.\n\n";
    Ok(format!("{header}{text}"))
}

/// Reads and checks the backup at `path` (at most [`MAX_BACKUP_BYTES`]).
pub fn parse_file(path: &Path) -> Result<Backup, String> {
    let bytes = crate::putty::read_bounded(path, MAX_BACKUP_BYTES)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .ok_or_else(|| {
            format!(
                "the file is larger than {} MiB",
                MAX_BACKUP_BYTES / (1024 * 1024)
            )
        })?;
    parse_bytes(&bytes)
}

/// Checks a backup (see the module notes); refused whole on the first problem.
pub fn parse_bytes(bytes: &[u8]) -> Result<Backup, String> {
    if bytes.len() > MAX_BACKUP_BYTES {
        return Err(format!(
            "the file is larger than {} MiB",
            MAX_BACKUP_BYTES / (1024 * 1024)
        ));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "the file isn't UTF-8 text".to_string())?;
    let file: BackupFile = toml::from_str(text).map_err(|e| {
        format!(
            "not a MyTerm backup: {}",
            e.message().lines().next().unwrap_or("unreadable")
        )
    })?;
    match file.myterm_backup {
        Some(BACKUP_VERSION) => {}
        Some(v) => {
            return Err(format!(
                "backup format {v} (this MyTerm reads format {BACKUP_VERSION})"
            ));
        }
        None => {
            return Err(
                "not a MyTerm backup (made with Export a backup of all sessions)".to_string(),
            );
        }
    }
    if file.version > FILE_VERSION {
        return Err("made by a newer MyTerm: update MyTerm to restore it".to_string());
    }
    if file.sessions.len() > MAX_SESSIONS {
        return Err(format!("more than {MAX_SESSIONS} sessions"));
    }
    let mut ids = HashSet::new();
    for e in &file.sessions {
        if e.id.trim().is_empty() {
            return Err(format!("session \u{201c}{}\u{201d} has no id", e.name));
        }
        if !ids.insert(e.id.as_str()) {
            return Err(format!("session id {} appears twice", e.id));
        }
    }
    let labels = EnvLabels::new(file.labels).map_err(|e| format!("environment labels: {e}"))?;
    let folder_records = file.folders;
    let mut folders: Vec<Vec<String>> = folder_records
        .iter()
        .map(|f| f.path.clone())
        .filter(|p| !p.is_empty())
        .collect();
    folders.sort();
    folders.dedup();
    Ok(Backup {
        entries: file.sessions,
        folders,
        folder_records,
        labels,
    })
}

/// Puts `bytes` in place of `path`: the file there now is kept beside it (returned), or a missing file is written.
fn put(path: &Path, bytes: &[u8]) -> std::io::Result<Option<PathBuf>> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => myterm_paths::store::replace_keeping(path, bytes).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
                std::fs::create_dir_all(dir)?;
            }
            myterm_paths::store::write_atomic(path, bytes, false).map(|()| None)
        }
        Err(e) => Err(e),
    }
}

/// Replaces the sessions file at `sessions` and the labels file at `labels` with `b` (see the module notes). The
/// caller loads both again afterwards.
pub fn restore(sessions: &Path, labels: &Path, b: &Backup) -> Result<Restored, String> {
    let session_text = crate::file_text(&crate::State {
        entries: b.entries.clone(),
        folders: b.folders.clone(),
        folder_records: b.folder_records.clone(),
    })?;
    let mut kept = Vec::new();
    let label_kept = if b.labels.is_empty() && !labels.exists() {
        None
    } else {
        put(labels, b.labels.to_toml().as_bytes())
            .map_err(|e| format!("environment labels not restored ({e}); nothing changed"))?
    };
    match put(sessions, session_text.as_bytes()) {
        Ok(k) => {
            kept.extend(label_kept);
            kept.extend(k);
            Ok(Restored { kept })
        }
        Err(e) => {
            // The sessions stay as they were: so do the labels.
            let back = match &label_kept {
                Some(k) => std::fs::read(k)
                    .and_then(|bytes| myterm_paths::store::write_atomic(labels, &bytes, false)),
                None if labels.exists() => std::fs::remove_file(labels),
                None => Ok(()),
            };
            Err(match back {
                Ok(()) => format!("sessions not restored ({e}); nothing changed"),
                Err(e2) => format!(
                    "sessions not restored ({e}), and the labels couldn't be put back ({e2}): the previous labels are in {}",
                    label_kept.map_or_else(|| "no file".to_string(), |k| k.display().to_string())
                ),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Op;
    use crate::env_labels::EnvColour;

    fn dir(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("MyTerm-backup-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("mkdir");
        d
    }

    fn label(name: &str, production_like: bool) -> EnvLabel {
        EnvLabel {
            name: name.into(),
            colour: EnvColour::Violet,
            production_like,
        }
    }

    /// A store with sessions in folders, an empty folder, tags, per-session settings and credentials.
    fn sample(at: &Path) -> (Store, EnvLabels) {
        let mut s = Store::load(at.join("sessions.toml")).expect("load");
        let mut a = crate::entry("core-sw", "192.0.2.1", Some("ops"), Some(2222));
        a.folder = vec!["DC".into(), "Core".into()];
        a.environment = Some("prod".into());
        a.credential = Some("c-0123456789abcdef".into());
        a.jump = Some("ops@bastion:22".into());
        a.notes = Some("two\nlines".into());
        a.paste.pacing = crate::PastePacing::Lines;
        a.paste.delay_ms = Some(120);
        s.add(a).expect("add");
        let mut b = crate::entry("dr-fw", "192.0.2.2", None, None);
        b.environment = Some("DR".into());
        b.kind = crate::Kind::Telnet;
        s.add(b).expect("add");
        s.apply(Op::CreateFolder(vec!["Empty".into()]))
            .expect("folder");
        let labels = EnvLabels::new(vec![label("DR", true), label("QA", false)]).expect("labels");
        (s, labels)
    }

    /// Acceptance 2: export then restore on a clean profile gives back the same sessions (ids, settings, tags),
    /// folders (the empty one too) and labels.
    #[test]
    fn export_then_restore_on_a_clean_profile_is_lossless() {
        let from = dir("from");
        let (store, labels) = sample(&from);
        let text = export_text(&store, &labels).expect("export");
        let backup = parse_bytes(text.as_bytes()).expect("reads");
        let to = dir("clean");
        let (sp, lp) = (to.join("sessions.toml"), to.join("environments.toml"));
        let done = restore(&sp, &lp, &backup).expect("restore");
        assert!(done.kept.is_empty(), "a clean profile has nothing to keep");
        let back = Store::load(&sp).expect("load");
        assert_eq!(back.entries(), store.entries());
        assert_eq!(back.folders, store.folders);
        assert!(back.folders().contains(&vec!["Empty".to_string()]));
        assert_eq!(EnvLabels::load(&lp).expect("labels"), labels);
    }

    /// Acceptance 3 (REG-032): the backup holds the credential's id only, never anything that looks like a secret.
    #[test]
    fn a_backup_holds_no_secrets_only_credential_ids() {
        let d = dir("secrets");
        let (store, labels) = sample(&d);
        let text = export_text(&store, &labels).expect("export");
        assert!(
            text.contains("credential = \"c-0123456789abcdef\""),
            "{text}"
        );
        let table: toml::Table = text.parse().expect("toml");
        fn keys(v: &toml::Value, out: &mut Vec<String>) {
            match v {
                toml::Value::Table(t) => {
                    for (k, v) in t {
                        out.push(k.to_lowercase());
                        keys(v, out);
                    }
                }
                toml::Value::Array(a) => a.iter().for_each(|v| keys(v, out)),
                _ => {}
            }
        }
        let mut all = Vec::new();
        keys(&toml::Value::Table(table), &mut all);
        for k in &all {
            for bad in ["password", "secret", "passphrase", "token", "private_key"] {
                assert!(!k.contains(bad), "key {k} in a backup");
            }
        }
    }

    /// Restoring over a profile replaces both files and keeps each one beside it.
    #[test]
    fn restore_replaces_and_keeps_the_current_files() {
        let from = dir("over-from");
        let (store, labels) = sample(&from);
        let backup = parse_bytes(export_text(&store, &labels).expect("e").as_bytes()).expect("r");
        let to = dir("over-to");
        let (sp, lp) = (to.join("sessions.toml"), to.join("environments.toml"));
        let mut mine = Store::load(&sp).expect("load");
        mine.add(crate::entry("mine", "192.0.2.9", None, None))
            .expect("add");
        EnvLabels::new(vec![label("Mine", false)])
            .expect("l")
            .save(&lp)
            .expect("save");
        let before = (
            std::fs::read(&sp).expect("s"),
            std::fs::read(&lp).expect("l"),
        );
        let done = restore(&sp, &lp, &backup).expect("restore");
        assert_eq!(done.kept.len(), 2);
        assert_eq!(std::fs::read(&done.kept[0]).expect("kept"), before.1);
        assert_eq!(std::fs::read(&done.kept[1]).expect("kept"), before.0);
        assert!(
            done.kept[1]
                .file_name()
                .expect("name")
                .to_string_lossy()
                .starts_with("sessions.toml.before-restore-")
        );
        assert_eq!(Store::load(&sp).expect("load").entries(), store.entries());
    }

    /// Acceptance 4 (REG-025, REG-013): hostile or foreign files are refused whole and nothing is written.
    #[test]
    fn hostile_or_foreign_files_are_refused_and_nothing_changes() {
        let d = dir("hostile");
        let (store, labels) = sample(&d);
        let good = export_text(&store, &labels).expect("export");
        let sp = d.join("sessions.toml");
        let before = std::fs::read(&sp).expect("read");
        let refused = |bytes: &[u8]| parse_bytes(bytes).expect_err("refused");
        assert!(refused(b"\xff\xfe").contains("UTF-8"));
        assert!(refused(&vec![b'#'; MAX_BACKUP_BYTES + 1]).contains("larger"));
        assert!(refused(b"version = 1\n").contains("not a MyTerm backup"));
        assert!(refused(b"myterm_backup = 2\n").contains("format 2"));
        assert!(
            refused(format!("myterm_backup = 1\nversion = {}\n", FILE_VERSION + 1).as_bytes())
                .contains("newer")
        );
        assert!(refused(b"myterm_backup = 1\nevil = 1\n").contains("not a MyTerm backup"));
        let dup = good.replacen("[[session]]", "[[session]]\nid = \"x\"\nname = \"a\"\nhost = \"h\"\n\n[[session]]\nid = \"x\"\nname = \"b\"\nhost = \"h\"\n\n[[session]]", 1);
        assert!(refused(dup.as_bytes()).contains("twice"));
        let bad_label = good.replace("name = \"QA\"", "name = \"prod\"");
        assert!(refused(bad_label.as_bytes()).contains("labels"));
        assert_eq!(std::fs::read(&sp).expect("read"), before, "nothing written");
    }
}
