//! SESS-112: connection health of saved sessions (last connected, last result, on-demand reachability).
//!
//! Metadata is local to this profile (`health.json` in the data folder) and never written into sessions.toml, a
//! linked folder or a shared file. There is no background polling: a record is updated when a connection attempt
//! reports its result, or when the user asks for a reachability check.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The outcome of a connection attempt or of a reachability check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectResult {
    Ok,
    AuthFailed,
    HostKeyStop,
    Unreachable,
}

impl ConnectResult {
    /// Short label shown in the tree tooltip and the result banner.
    pub fn label(self) -> &'static str {
        match self {
            ConnectResult::Ok => "ok",
            ConnectResult::AuthFailed => "auth failed",
            ConnectResult::HostKeyStop => "host-key stop",
            ConnectResult::Unreachable => "unreachable",
        }
    }
}

/// Map a failed connection attempt (category and message from the SSH engine) to a health result.
pub fn classify_failure(category: &str, message: &str) -> ConnectResult {
    let m = message.to_ascii_lowercase();
    if category.eq_ignore_ascii_case("host-key") || m.contains("host key") {
        ConnectResult::HostKeyStop
    } else if category.eq_ignore_ascii_case("auth")
        || m.contains("auth")
        || m.contains("permission denied")
        || m.contains("password")
        || m.contains("passphrase")
    {
        ConnectResult::AuthFailed
    } else {
        ConnectResult::Unreachable
    }
}

/// What is known about one session's connection health.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct HealthEntry {
    /// Unix seconds of the last successful sign-in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_connected: Option<u64>,
    /// The last outcome (a connection attempt or a reachability check).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_result: Option<ConnectResult>,
}

/// Local health records, keyed by saved session id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct HealthStore {
    #[serde(default)]
    entries: BTreeMap<String, HealthEntry>,
}

impl HealthStore {
    pub fn entry(&self, id: &str) -> Option<&HealthEntry> {
        self.entries.get(id)
    }

    /// Record the result of a connection attempt. A successful sign-in also stamps `last_connected`.
    pub fn record_result(&mut self, id: &str, result: ConnectResult, now: u64) {
        let e = self.entries.entry(id.to_string()).or_default();
        e.last_result = Some(result);
        if result == ConnectResult::Ok {
            e.last_connected = Some(now);
        }
    }

    /// Record the outcome of an on-demand reachability check (never changes `last_connected`).
    pub fn record_check(&mut self, id: &str, reachable: bool) {
        let e = self.entries.entry(id.to_string()).or_default();
        e.last_result = Some(if reachable {
            ConnectResult::Ok
        } else {
            ConnectResult::Unreachable
        });
    }

    /// One-line summary for the session row tooltip; `None` when the session has no record.
    pub fn summary(&self, id: &str) -> Option<String> {
        let e = self.entry(id)?;
        let mut parts = Vec::new();
        match e.last_connected {
            Some(t) => parts.push(format!("Last connected {}", format_utc(t))),
            None => parts.push("Never connected".to_string()),
        }
        if let Some(r) = e.last_result {
            parts.push(format!("last result: {}", r.label()));
        }
        Some(format!("Health: {}", parts.join(" · ")))
    }

    pub fn load_from(path: &Path) -> HealthStore {
        std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        myterm_paths::store::write_atomic(path, &bytes, true)
    }
}

/// Where the local health file lives (`health.json` in the data folder); never in demo mode.
pub fn path() -> Option<PathBuf> {
    if std::env::var_os("myterm_DEMO").is_some() {
        return None;
    }
    myterm_sessions::data_dir().map(|d| d.join("health.json"))
}

pub fn load() -> HealthStore {
    match path() {
        Some(p) => HealthStore::load_from(&p),
        None => HealthStore::default(),
    }
}

pub fn save(store: &HealthStore) {
    if let Some(p) = path() {
        let _ = store.save_to(&p);
    }
}

/// Current Unix time in seconds.
pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Format Unix seconds as `YYYY-MM-DD HH:MM UTC`.
pub fn format_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02} UTC",
        rem / 3600,
        (rem % 3600) / 60
    )
}

/// Days since 1970-01-01 to (year, month, day), after Howard Hinnant's `civil_from_days`.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// On-demand reachability check: a TCP connect with a short timeout. Blocking; run off the UI thread.
pub fn check_reachability(host: &str, port: u16, timeout: Duration) -> Result<(), String> {
    let addrs = (host, port)
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .collect::<Vec<_>>();
    if addrs.is_empty() {
        return Err("no address".to_string());
    }
    let mut last = String::new();
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, timeout) {
            Ok(_) => return Ok(()),
            Err(e) => last = e.to_string(),
        }
    }
    Err(last)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::TcpListener;

    #[test]
    fn results_and_timestamps_are_recorded() {
        let mut h = HealthStore::default();
        assert!(h.summary("a").is_none());
        h.record_result("a", ConnectResult::Unreachable, 100);
        assert_eq!(h.entry("a").unwrap().last_connected, None);
        assert_eq!(
            h.entry("a").unwrap().last_result,
            Some(ConnectResult::Unreachable)
        );
        assert_eq!(
            h.summary("a").unwrap(),
            "Health: Never connected · last result: unreachable"
        );
        h.record_result("a", ConnectResult::Ok, 1_798_848_000);
        assert_eq!(h.entry("a").unwrap().last_connected, Some(1_798_848_000));
        assert_eq!(
            h.summary("a").unwrap(),
            "Health: Last connected 2027-01-02 00:00 UTC · last result: ok"
        );
        h.record_check("a", false);
        assert_eq!(h.entry("a").unwrap().last_connected, Some(1_798_848_000));
        assert_eq!(
            h.entry("a").unwrap().last_result,
            Some(ConnectResult::Unreachable)
        );
        h.record_check("a", true);
        assert_eq!(h.entry("a").unwrap().last_result, Some(ConnectResult::Ok));
        assert_eq!(h.entries.len(), 1);
    }

    #[test]
    fn failure_classification() {
        assert_eq!(
            classify_failure("auth", "denied"),
            ConnectResult::AuthFailed
        );
        assert_eq!(
            classify_failure("server", "Permission denied (publickey)"),
            ConnectResult::AuthFailed
        );
        assert_eq!(
            classify_failure("host-key", "changed"),
            ConnectResult::HostKeyStop
        );
        assert_eq!(
            classify_failure("protocol", "Host key verification failed"),
            ConnectResult::HostKeyStop
        );
        assert_eq!(
            classify_failure("network", "connection refused"),
            ConnectResult::Unreachable
        );
        assert_eq!(
            classify_failure("timeout", "timed out"),
            ConnectResult::Unreachable
        );
        assert_eq!(ConnectResult::Ok.label(), "ok");
        assert_eq!(ConnectResult::AuthFailed.label(), "auth failed");
        assert_eq!(ConnectResult::HostKeyStop.label(), "host-key stop");
        assert_eq!(ConnectResult::Unreachable.label(), "unreachable");
    }

    #[test]
    fn utc_formatting() {
        assert_eq!(format_utc(0), "1970-01-01 00:00 UTC");
        assert_eq!(format_utc(86_399), "1970-01-01 23:59 UTC");
        assert_eq!(format_utc(1_798_848_000), "2027-01-02 00:00 UTC");
        assert_eq!(format_utc(1_709_164_800), "2024-02-29 00:00 UTC");
    }

    #[test]
    fn round_trip_through_a_local_file() {
        let dir =
            std::env::temp_dir().join(format!("myterm-health-{}-roundtrip", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("health.json");
        let mut h = HealthStore::default();
        h.record_result("s1", ConnectResult::AuthFailed, 10);
        h.record_result("s2", ConnectResult::Ok, 1_798_848_000);
        h.save_to(&file).expect("save");
        let back = HealthStore::load_from(&file);
        assert_eq!(back, h);
        assert!(
            HealthStore::load_from(&dir.join("missing.json"))
                .entries
                .is_empty()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reachability_check_against_a_local_listener() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let t = Duration::from_millis(500);
        assert_eq!(check_reachability("127.0.0.1", port, t), Ok(()));
        // Accept one connection in the background so the check closes cleanly.
        let _ = listener.accept().map(|(mut s, _)| {
            let _ = s.write_all(b"");
        });
        drop(listener);
        // The port is now closed: the check reports a failure rather than hanging.
        assert!(check_reachability("127.0.0.1", port, t).is_err());
    }
}
