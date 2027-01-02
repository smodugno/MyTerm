//! SAFE-102: local audit log of app actions.
//!
//! The log is append-only and hash-chained: every record stores the hash of the previous record and a SHA-256 hash
//! of its own fields, so an edited, removed, reordered or truncated line breaks [`AuditLog::records`]. One record is
//! one line of JSON, stored in the local profile (`audit.log`). Details are short summaries written by the app, never
//! terminal output: escape sequences and control characters are stripped and the text is capped, so a record can
//! never carry a screen, a password or more than one line. Nothing here uses the network.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

/// The hash a first record points to (no previous record).
pub const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";
/// The longest detail kept, in characters.
pub const MAX_DETAIL_CHARS: usize = 200;
/// The largest log file read back, in bytes.
const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;

/// The app actions recorded by the audit log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    Connect,
    Disconnect,
    HostKeyAccept,
    HostKeyReject,
    Transfer,
    Policy,
    InputLock,
}

impl AuditAction {
    /// The stable name written to the file and the hash.
    pub fn name(self) -> &'static str {
        match self {
            AuditAction::Connect => "connect",
            AuditAction::Disconnect => "disconnect",
            AuditAction::HostKeyAccept => "host_key_accept",
            AuditAction::HostKeyReject => "host_key_reject",
            AuditAction::Transfer => "transfer",
            AuditAction::Policy => "policy",
            AuditAction::InputLock => "input_lock",
        }
    }
}

/// One audit record (one line of the file).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuditRecord {
    /// 1-based position in the chain.
    pub seq: u64,
    /// Unix seconds (UTC).
    pub time: u64,
    pub action: AuditAction,
    /// A bounded, one-line summary (see [`clean_detail`]).
    pub detail: String,
    /// The hash of the previous record, or [`GENESIS`] for the first one.
    pub prev: String,
    /// SHA-256 of this record's fields and `prev`.
    pub hash: String,
}

/// What can be wrong with the audit log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditError {
    Io(String),
    Corrupt(String),
}

impl fmt::Display for AuditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AuditError::Io(why) => write!(f, "audit log: {why}"),
            AuditError::Corrupt(why) => write!(f, "audit log is corrupt: {why}"),
        }
    }
}

impl std::error::Error for AuditError {}

/// Removes escape sequences (CSI, OSC, two-byte escapes and charset selects) and replaces other control characters
/// with a space, trims, and caps the text at [`MAX_DETAIL_CHARS`] characters (with a trailing `…` when cut). The
/// result is always one line and never contains an ESC byte.
pub fn clean_detail(s: &str) -> String {
    let mut out = String::with_capacity(s.len().min(MAX_DETAIL_CHARS));
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            match chars.peek().copied() {
                // CSI: ESC [ ... final byte 0x40..=0x7E
                Some('[') => {
                    chars.next();
                    for n in chars.by_ref() {
                        if ('\u{40}'..='\u{7e}').contains(&n) {
                            break;
                        }
                    }
                }
                // OSC: ESC ] ... BEL or ESC \
                Some(']') => {
                    chars.next();
                    for n in chars.by_ref() {
                        if n == '\u{7}' {
                            break;
                        }
                        if n == '\u{1b}' {
                            if chars.peek() == Some(&'\\') {
                                chars.next();
                            }
                            break;
                        }
                    }
                }
                // Charset select: ESC ( x / ESC ) x
                Some('(' | ')') => {
                    chars.next();
                    chars.next();
                }
                Some(_) => {
                    chars.next();
                }
                None => {}
            }
            continue;
        }
        if c.is_control() {
            out.push(' ');
            continue;
        }
        out.push(c);
    }
    let trimmed = out.trim();
    if trimmed.chars().count() <= MAX_DETAIL_CHARS {
        return trimmed.to_string();
    }
    let mut cut: String = trimmed.chars().take(MAX_DETAIL_CHARS).collect();
    cut.push('…');
    cut
}

fn hash_record(seq: u64, time: u64, action: AuditAction, detail: &str, prev: &str) -> String {
    let mut h = Sha256::new();
    h.update(seq.to_string().as_bytes());
    h.update(b"\x1f");
    h.update(time.to_string().as_bytes());
    h.update(b"\x1f");
    h.update(action.name().as_bytes());
    h.update(b"\x1f");
    h.update(detail.as_bytes());
    h.update(b"\x1f");
    h.update(prev.as_bytes());
    let digest = h.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}

impl AuditRecord {
    fn compute_hash(&self) -> String {
        hash_record(self.seq, self.time, self.action, &self.detail, &self.prev)
    }
}

/// Parses and verifies a log text: every line must be a valid record with the next `seq`, the previous record's hash
/// as `prev`, and a matching `hash`. Returns the records in file order.
pub fn parse_and_verify(text: &str) -> Result<Vec<AuditRecord>, AuditError> {
    let mut out: Vec<AuditRecord> = Vec::new();
    let mut prev = GENESIS.to_string();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            return Err(AuditError::Corrupt(format!("line {} is empty", i + 1)));
        }
        let r: AuditRecord = serde_json::from_str(line)
            .map_err(|e| AuditError::Corrupt(format!("line {}: {e}", i + 1)))?;
        let want_seq = out.len() as u64 + 1;
        if r.seq != want_seq {
            return Err(AuditError::Corrupt(format!(
                "line {}: expected seq {want_seq}, found {}",
                i + 1,
                r.seq
            )));
        }
        if r.prev != prev {
            return Err(AuditError::Corrupt(format!(
                "line {}: previous hash does not match",
                i + 1
            )));
        }
        if r.hash != r.compute_hash() {
            return Err(AuditError::Corrupt(format!(
                "line {}: hash does not match the contents",
                i + 1
            )));
        }
        prev = r.hash.clone();
        out.push(r);
    }
    Ok(out)
}

/// An append-only, hash-chained audit log at `path`.
#[derive(Debug, Clone)]
pub struct AuditLog {
    path: PathBuf,
}

impl AuditLog {
    /// The local audit log in the profile data folder (`audit.log`).
    pub fn local() -> Option<AuditLog> {
        crate::data_dir()
            .map(|d| d.join("audit.log"))
            .map(|path| AuditLog { path })
    }

    /// Opens the log at `path`, verifying the existing chain (a missing file is an empty log; a corrupt file is
    /// refused, so new records are never appended to a broken chain).
    pub fn open(path: impl Into<PathBuf>) -> Result<AuditLog, AuditError> {
        let log = AuditLog { path: path.into() };
        log.records()?;
        Ok(log)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reads and verifies every record.
    pub fn records(&self) -> Result<Vec<AuditRecord>, AuditError> {
        let meta = match std::fs::metadata(&self.path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(AuditError::Io(e.to_string())),
        };
        if meta.len() > MAX_FILE_BYTES {
            return Err(AuditError::Corrupt("the file is too large".into()));
        }
        let file = std::fs::File::open(&self.path).map_err(|e| AuditError::Io(e.to_string()))?;
        let mut text = String::new();
        for line in BufReader::new(file).lines() {
            let line = line.map_err(|e| AuditError::Io(e.to_string()))?;
            text.push_str(&line);
            text.push('\n');
        }
        parse_and_verify(&text)
    }

    /// Appends one record for `action` with a cleaned `detail`, at `time` (Unix seconds). Existing bytes are never
    /// rewritten: the new line is appended after them.
    pub fn append(
        &self,
        action: AuditAction,
        detail: &str,
        time: u64,
    ) -> Result<AuditRecord, AuditError> {
        let prev_records = self.records()?;
        let (seq, prev) = match prev_records.last() {
            Some(r) => (r.seq + 1, r.hash.clone()),
            None => (1, GENESIS.to_string()),
        };
        let detail = clean_detail(detail);
        let mut record = AuditRecord {
            seq,
            time,
            action,
            detail,
            prev,
            hash: String::new(),
        };
        record.hash = record.compute_hash();
        let line = serde_json::to_string(&record)
            .map_err(|e| AuditError::Io(format!("can't encode the record: {e}")))?;
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| AuditError::Io(e.to_string()))?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|e| AuditError::Io(e.to_string()))?;
        file.write_all(line.as_bytes())
            .and_then(|_| file.write_all(b"\n"))
            .and_then(|_| file.flush())
            .map_err(|e| AuditError::Io(e.to_string()))?;
        Ok(record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn tmp_file(name: &str) -> PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "myterm-audit-{name}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir.join("audit.log")
    }

    #[test]
    fn append_builds_a_verified_hash_chain() {
        let path = tmp_file("chain");
        let log = AuditLog::open(&path).expect("open");
        let a = log
            .append(AuditAction::Connect, "web-1: ok", 1_700_000_000)
            .expect("a");
        let b = log
            .append(
                AuditAction::HostKeyAccept,
                "web-1 key trusted",
                1_700_000_010,
            )
            .expect("b");
        let c = log
            .append(AuditAction::InputLock, "input lock on", 1_700_000_020)
            .expect("c");
        assert_eq!((a.seq, b.seq, c.seq), (1, 2, 3));
        assert_eq!(a.prev, GENESIS);
        assert_eq!(b.prev, a.hash);
        assert_eq!(c.prev, b.hash);
        assert_eq!(a.hash.len(), 64);
        let records = AuditLog::open(&path)
            .expect("reopen")
            .records()
            .expect("records");
        assert_eq!(records, vec![a, b, c]);
    }

    #[test]
    fn editing_a_record_breaks_the_chain() {
        let path = tmp_file("tamper-edit");
        let log = AuditLog::open(&path).expect("open");
        log.append(AuditAction::Connect, "web-1: ok", 1)
            .expect("r1");
        log.append(AuditAction::Transfer, "upload ok", 2)
            .expect("r2");
        let text = std::fs::read_to_string(&path).expect("read");
        let edited = text.replacen("upload ok", "upload denied", 1);
        assert_ne!(edited, text);
        assert!(matches!(
            parse_and_verify(&edited),
            Err(AuditError::Corrupt(_))
        ));
        let reopened = AuditLog::open(&path);
        assert!(reopened.is_ok(), "the untouched file still verifies");
        std::fs::write(&path, edited).expect("write");
        assert!(matches!(AuditLog::open(&path), Err(AuditError::Corrupt(_))));
        assert!(
            log.append(AuditAction::Disconnect, "x", 3).is_err(),
            "nothing is appended to a corrupt chain"
        );
    }

    #[test]
    fn removing_or_reordering_a_line_is_detected() {
        let path = tmp_file("tamper-lines");
        let log = AuditLog::open(&path).expect("open");
        log.append(AuditAction::Connect, "a", 1).expect("r1");
        log.append(AuditAction::Connect, "b", 2).expect("r2");
        log.append(AuditAction::Connect, "c", 3).expect("r3");
        let text = std::fs::read_to_string(&path).expect("read");
        let lines: Vec<&str> = text.lines().collect();
        let removed = format!("{}\n{}\n", lines[0], lines[2]);
        assert!(matches!(
            parse_and_verify(&removed),
            Err(AuditError::Corrupt(_))
        ));
        let reordered = format!("{}\n{}\n{}\n", lines[0], lines[2], lines[1]);
        assert!(matches!(
            parse_and_verify(&reordered),
            Err(AuditError::Corrupt(_))
        ));
        let truncated = &lines[1][..lines[1].len() - 5];
        assert!(parse_and_verify(truncated).is_err());
    }

    #[test]
    fn cleaning_strips_escape_sequences_and_control_characters() {
        let dirty = "\u{1b}[31mred\u{1b}[0m\u{1b}]0;title\u{7}\nline2\t\u{1b}(B\u{0}end";
        let clean = clean_detail(dirty);
        assert!(!clean.contains('\u{1b}'));
        assert!(!clean.contains('\n'));
        assert!(!clean.contains('\t'));
        assert!(!clean.contains('\u{0}'));
        assert!(!clean.contains('\u{7}'));
        assert!(clean.contains("red"));
        assert!(clean.contains("line2"));
        assert!(clean.contains("end"));
    }

    #[test]
    fn details_are_capped_and_a_record_stays_one_line() {
        let long = "x".repeat(500);
        let clean = clean_detail(&long);
        assert_eq!(clean.chars().count(), MAX_DETAIL_CHARS + 1);
        assert!(clean.ends_with('…'));
        let path = tmp_file("oneline");
        let log = AuditLog::open(&path).expect("open");
        let r = log
            .append(
                AuditAction::Connect,
                "\u{1b}[2Jpassword hunter2\nmore terminal output",
                5,
            )
            .expect("append");
        assert_eq!(r.detail.lines().count(), 1);
        let text = std::fs::read_to_string(&path).expect("read");
        assert_eq!(text.lines().count(), 1, "one record is one line");
        assert!(!text.contains('\u{1b}'));
    }

    #[test]
    fn append_only_keeps_existing_bytes_untouched() {
        let path = tmp_file("append-only");
        let log = AuditLog::open(&path).expect("open");
        log.append(AuditAction::Connect, "first", 1).expect("r1");
        let before = std::fs::read(&path).expect("read");
        log.append(AuditAction::Disconnect, "second", 2)
            .expect("r2");
        log.append(AuditAction::Policy, "third", 3).expect("r3");
        let after = std::fs::read(&path).expect("read");
        assert!(
            after.starts_with(&before),
            "the previous bytes are unchanged"
        );
        assert_eq!(log.records().expect("records").len(), 3);
    }

    #[test]
    fn missing_file_is_empty_and_corrupt_file_is_refused() {
        let path = tmp_file("missing");
        let log = AuditLog::open(&path).expect("open missing");
        assert!(log.records().expect("records").is_empty());
        assert!(!path.exists());
        log.append(AuditAction::Transfer, "one", 7).expect("append");
        let mut text = std::fs::read_to_string(&path).expect("read");
        text.push_str("not json\n");
        std::fs::write(&path, text).expect("write");
        assert!(matches!(
            AuditLog::open(&path),
            Err(AuditError::Corrupt(_)) | Err(AuditError::Io(_))
        ));
    }
}
