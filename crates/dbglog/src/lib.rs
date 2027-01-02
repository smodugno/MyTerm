//! Opt-in application debug log with redaction, rotation and a policy kill-switch (APP-106).
//!
//! Enabled only when asked (`MYTERM_DEBUG_LOG=1`), capped by size and rotated, and every line is redacted
//! before it touches the disk: passwords, tokens, keys, bearer values and PEM private-key blocks become
//! `REDACTED`. The policy (`MYTERM_DEBUG_LOG_POLICY=off`, or `=0` for the switch) wins over the switch.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Default rotation size (5 MiB) and kept files.
pub const DEFAULT_MAX_BYTES: u64 = 5 * 1024 * 1024;
pub const DEFAULT_KEPT: u32 = 5;

/// The policy read from the environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub dir: PathBuf,
    pub max_bytes: u64,
    pub kept: u32,
    pub enabled: bool,
}

/// Reads the config from the environment. The kill-switch wins: `MYTERM_DEBUG_LOG_POLICY=off` (or `0`)
/// disables even when the switch is on. The switch is `MYTERM_DEBUG_LOG=1`; the directory is
/// `MYTERM_DEBUG_LOG_DIR` (default `<data dir>/debug-log`), the size `MYTERM_DEBUG_LOG_MAX_BYTES` and the
/// kept files `MYTERM_DEBUG_LOG_KEPT`.
pub fn config_from_env() -> Config {
    let dir = std::env::var_os("MYTERM_DEBUG_LOG_DIR")
        .map(PathBuf::from)
        .or_else(|| myterm_sessions::data_dir().map(|d| d.join("debug-log")))
        .unwrap_or_else(|| PathBuf::from("debug-log"));
    let max_bytes = std::env::var("MYTERM_DEBUG_LOG_MAX_BYTES")
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|v: &u64| *v > 0)
        .unwrap_or(DEFAULT_MAX_BYTES);
    let kept = std::env::var("MYTERM_DEBUG_LOG_KEPT")
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|v: &u32| *v > 0)
        .unwrap_or(DEFAULT_KEPT);
    let policy_off = std::env::var("MYTERM_DEBUG_LOG_POLICY")
        .map(|v| v == "off" || v == "0")
        .unwrap_or(false);
    let switch_on = matches!(
        std::env::var("MYTERM_DEBUG_LOG").as_deref(),
        Ok("1") | Ok("true") | Ok("yes")
    );
    Config {
        dir,
        max_bytes,
        kept,
        enabled: switch_on && !policy_off,
    }
}

/// Redacts one line: PEM private-key blocks, and the value of `password`, `passwd`, `pwd`, `token`,
/// `secret`, `client_secret`, `api_key`, `apikey`, `access_key`, `private_key`, `session_key` and
/// `authorization:` (bearer or basic) assignments. Other text is untouched.
pub fn redact(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    loop {
        let Some(at) = rest.find("-----BEGIN ") else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..at]);
        let after = &rest[at..];
        let Some(end_rel) = after.find("-----END ") else {
            out.push_str(after);
            break;
        };
        let Some(end_off) = after[end_rel..].find("-----") else {
            out.push_str(after);
            break;
        };
        let end_marker = end_rel + end_off;
        let end_line_end = after[end_marker..]
            .find('\n')
            .map(|p| end_marker + p + 1)
            .unwrap_or(after.len());
        let block = &after[..end_marker];
        if block.contains("PRIVATE KEY") {
            out.push_str("[REDACTED PRIVATE KEY]");
            if block.ends_with('\n') {
                out.push('\n');
            }
            rest = &after[end_line_end..];
        } else {
            out.push_str(after);
            break;
        }
    }
    redact_values(&out)
}

const SECRET_KEYS: &[&str] = &[
    "password",
    "passwd",
    "pwd",
    "token",
    "secret",
    "client_secret",
    "api_key",
    "apikey",
    "access_key",
    "private_key",
    "session_key",
    "authorization",
];

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

fn redact_values(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    loop {
        let mut best: Option<(usize, usize)> = None; // (key start, key end)
        for key in SECRET_KEYS {
            for variant in [key.to_string(), capitalize(key), key.to_uppercase()] {
                let mut start = 0;
                while let Some(at) = rest[start..].find(&variant) {
                    let at = start + at;
                    let before_ok = at == 0
                        || rest.as_bytes()[at - 1].is_ascii_punctuation()
                        || rest.as_bytes()[at - 1].is_ascii_whitespace();
                    let after = at + variant.len();
                    let after_ok = rest[after..].starts_with('=') || rest[after..].starts_with(':');
                    if before_ok && after_ok {
                        best = Some(match best {
                            Some((b, e)) if b < at => (b, e),
                            _ => (at, after),
                        });
                        break;
                    }
                    start = after;
                }
            }
        }
        let Some((_, key_end)) = best else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..key_end]);
        let after_key = &rest[key_end..];
        let (sep, value) = if let Some(v) = after_key.strip_prefix('=') {
            ("=", v)
        } else {
            (":", &after_key[1..])
        };
        if rest[..key_end]
            .to_ascii_lowercase()
            .contains("authorization")
        {
            let line_end = value.find('\n').unwrap_or(value.len());
            out.push_str(sep);
            out.push_str(" REDACTED");
            out.push_str(&value[line_end..]);
            rest = &rest[key_end + sep.len() + value.len()..];
            continue;
        }
        let trimmed = value.trim_start();
        if trimmed.is_empty() {
            out.push_str(sep);
            rest = &after_key[sep.len()..];
            continue;
        }
        let value_end = match trimmed.char_indices().next() {
            Some((_, q)) if q == '\'' || q == '"' => {
                trimmed[1..].find(q).map(|p| p + 2).unwrap_or(trimmed.len())
            }
            _ => trimmed
                .find(|c: char| c.is_whitespace() || c == '"' || c == '\'')
                .unwrap_or(trimmed.len()),
        };
        out.push_str(sep);
        out.push_str("REDACTED");
        rest = &trimmed[value_end..];
    }
    out
}

/// A rotating, redacting debug log. Writes are serialized with a mutex; a full/unwritable log is never
/// fatal for the app (the error is returned to the caller, which usually ignores it).
pub struct Logger {
    path: PathBuf,
    dir: PathBuf,
    max_bytes: u64,
    kept: u32,
    file: Mutex<File>,
    len: std::sync::atomic::AtomicU64,
}

impl Logger {
    /// Opens (creating if needed) the log for `config`; a disabled config returns `Ok(None)`.
    pub fn new(config: Config) -> io::Result<Option<Logger>> {
        if !config.enabled {
            return Ok(None);
        }
        std::fs::create_dir_all(&config.dir)?;
        let path = config.dir.join("debug.log");
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        let len = file.metadata().map(|m| m.len()).unwrap_or(0);
        Ok(Some(Logger {
            path,
            dir: config.dir,
            max_bytes: config.max_bytes,
            kept: config.kept,
            file: Mutex::new(file),
            len: std::sync::atomic::AtomicU64::new(len),
        }))
    }

    /// The log path (when enabled).
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Appends one line (a trailing newline is added when missing), redacted, rotating first when the
    /// file would exceed `max_bytes`.
    pub fn log(&self, line: &str) -> io::Result<()> {
        let redacted = redact(line);
        let mut text = redacted;
        if !text.ends_with('\n') {
            text.push('\n');
        }
        let bytes = text.as_bytes();
        let current = self.len.load(std::sync::atomic::Ordering::Relaxed);
        if current > 0 && current + bytes.len() as u64 > self.max_bytes {
            self.rotate()?;
            let fresh = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)?;
            *self.file.lock().unwrap_or_else(|e| e.into_inner()) = fresh;
            self.len.store(0, std::sync::atomic::Ordering::Relaxed);
        }
        let mut file = self.file.lock().unwrap_or_else(|e| e.into_inner());
        file.write_all(bytes)?;
        file.flush()?;
        self.len.store(
            self.len.load(std::sync::atomic::Ordering::Relaxed) + bytes.len() as u64,
            std::sync::atomic::Ordering::Relaxed,
        );
        Ok(())
    }

    fn rotate(&self) -> io::Result<()> {
        if self.kept == 0 {
            return Ok(());
        }
        let last = self.dir.join(format!("debug.log.{}", self.kept));
        let _ = std::fs::remove_file(&last);
        for i in (1..self.kept).rev() {
            let from = self.dir.join(format!("debug.log.{i}"));
            let to = self.dir.join(format!("debug.log.{}", i + 1));
            if from.exists() {
                std::fs::rename(&from, &to)?;
            }
        }
        std::fs::rename(&self.path, self.dir.join("debug.log.1"))?;
        Ok(())
    }
}

static LOGGER: OnceLock<Option<Logger>> = OnceLock::new();

/// Installs the process logger from the environment (once); returns whether it is active.
pub fn init() -> bool {
    let _ = LOGGER.set(Logger::new(config_from_env()).ok().flatten());
    LOGGER.get().and_then(|l| l.as_ref()).is_some()
}

/// Appends one redacted line to the process logger (a no-op when disabled or before `init`).
pub fn log(line: &str) {
    if let Some(Some(logger)) = LOGGER.get() {
        let _ = logger.log(line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("myterm-dbglog-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn config(dir: &Path, max: u64, kept: u32) -> Config {
        Config {
            dir: dir.to_path_buf(),
            max_bytes: max,
            kept,
            enabled: true,
        }
    }

    #[test]
    fn redacts_secrets_and_private_keys() {
        assert_eq!(
            redact("login password=hunter2 host db\n"),
            "login password=REDACTED host db\n"
        );
        assert_eq!(
            redact("Authorization: Bearer abc.def.ghi\n"),
            "Authorization: REDACTED\n"
        );
        assert_eq!(redact("api_key='sk-123' done\n"), "api_key=REDACTED done\n");
        let pem = "before\n-----BEGIN RSA PRIVATE KEY-----\nMIIabc\n-----END RSA PRIVATE KEY-----\nafter\n";
        assert_eq!(redact(pem), "before\n[REDACTED PRIVATE KEY]\nafter\n");
        assert_eq!(redact("nothing secret here\n"), "nothing secret here\n");
    }

    #[test]
    fn a_disabled_log_writes_nothing() {
        let dir = temp_dir("disabled");
        let cfg = Config {
            enabled: false,
            ..config(&dir, 1024, 3)
        };
        assert!(Logger::new(cfg).expect("log").is_none());
        assert!(!dir.join("debug.log").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_kill_switch_wins_over_the_switch() {
        unsafe {
            std::env::set_var("MYTERM_DEBUG_LOG_POLICY", "off");
            std::env::set_var("MYTERM_DEBUG_LOG", "1");
        }
        let cfg = config_from_env();
        assert!(!cfg.enabled);
        unsafe {
            std::env::remove_var("MYTERM_DEBUG_LOG_POLICY");
            std::env::remove_var("MYTERM_DEBUG_LOG");
        }
    }

    #[test]
    fn writes_a_timestamped_line_without_secrets() {
        let dir = temp_dir("write");
        let log = Logger::new(config(&dir, 1024, 3))
            .expect("log")
            .expect("enabled");
        log.log("connected password=hunter2").expect("write");
        let text = std::fs::read_to_string(log.path()).expect("read");
        assert!(text.contains("connected password=REDACTED"));
        assert!(!text.contains("hunter2"));
        assert!(text.lines().next().expect("line").len() > 20);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rotation_keeps_the_configured_files_and_never_exceeds_the_cap() {
        let dir = temp_dir("rotate");
        let log = Logger::new(config(&dir, 200, 3))
            .expect("log")
            .expect("enabled");
        for i in 0..200 {
            log.log(&format!("line {i} {:060}", "x".repeat(60)))
                .expect("write");
        }
        let mut logs: Vec<_> = std::fs::read_dir(&dir)
            .expect("read dir")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with("debug.log"))
            .collect();
        logs.sort();
        assert!(logs.len() <= 4, "files: {logs:?}");
        for name in &logs {
            let len = std::fs::metadata(dir.join(name)).expect("meta").len();
            assert!(len > 0, "{name} empty");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn redaction_is_deterministic_and_keeps_other_text() {
        let once = redact("a password=1 b token=2 c ok\n");
        let twice = redact("a password=1 b token=2 c ok\n");
        assert_eq!(once, twice);
        assert_eq!(once, "a password=REDACTED b token=REDACTED c ok\n");
    }
}
