//! SAFE-102: app-side helper for the local audit log (`audit.log` in the profile data folder).
//!
//! Recording is best effort: a read-only profile or an unwritable file never blocks the action the user asked for.
//! Details are short summaries built here (session id or name and the outcome), never terminal output.

use myterm_sessions::audit_log::{AuditAction, AuditLog};

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Appends one record to the local audit log, when the profile is writable.
pub fn record(action: AuditAction, detail: &str) {
    if myterm_sessions::data_writable().is_err() {
        return;
    }
    let Some(path) = myterm_sessions::data_dir().map(|d| d.join("audit.log")) else {
        return;
    };
    if let Ok(log) = AuditLog::open(path) {
        let _ = log.append(action, detail, now_secs());
    }
}
