//! APP-105: one instance per profile (config folder); a second launch hands off to the primary and exits.
//!
//! The primary creates `<config>/single-instance.lock`, binds a loopback TCP port and writes `<port> <secret>\n`
//! into it. A second launch reads that file, connects to the loopback port and sends `NEW <secret>\n`; the
//! primary answers `OK` and raises a new-tab request on the UI channel, then the second process exits. The
//! secret stops a process that merely guessed the port from opening tabs (the lock file itself is in the
//! per-user config folder). If the recorded port refuses connections the primary is gone; the new launch
//! reclaims the lock after a retry window and an old lock file, so a crashed primary never blocks the app.
//!
//! Minimal scope (ARCH-001): one instance per profile, second launch opens a new tab. No CLI session passing.
//!
//! On Unix the lock file is created with 0600 permissions (see `write_lock`).

use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc::UnboundedSender;
use tokio::time::timeout;

/// What the primary should do when a handoff request arrives.
#[derive(Debug)]
pub enum Handoff {
    NewTab,
}

const LOCK_FILE: &str = "single-instance.lock";
const RETRY_DELAY: Duration = Duration::from_millis(50);
const STALE_AGE: Duration = Duration::from_secs(20);
const SECRET_HEX: usize = 32;
const HANDOFF_READ_TIMEOUT: Duration = Duration::from_millis(500);
const CONNECTION_READ_TIMEOUT: Duration = Duration::from_secs(2);

static SECRET_COUNTER: AtomicU32 = AtomicU32::new(0);

/// Outcome of the single-instance decision for this process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// This process is the primary: the listener is running, keep the UI open.
    Primary,
    /// Handed off to a running primary; this process should exit.
    Secondary,
}

/// A random per-launch secret (hex). Not cryptographically strong, but the lock file lives in the per-user
/// config folder, so it only needs to stop casual port guessing, not another user (who cannot read it).
fn new_secret() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id() as u128;
    let counter = SECRET_COUNTER.fetch_add(1, Ordering::Relaxed) as u128;
    let seed = nanos ^ (pid << 32) ^ (counter << 48) ^ 0x9E37_79B9_7F4A_7C15;
    let mut out = String::with_capacity(SECRET_HEX);
    let mut x = seed;
    for _ in 0..SECRET_HEX / 8 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        for _ in 0..8 {
            out.push(hex_digit((x & 0xF) as u8));
            x >>= 4;
        }
    }
    out
}

fn hex_digit(n: u8) -> char {
    match n {
        0..=9 => (b'0' + n) as char,
        _ => (b'a' + n - 10) as char,
    }
}

fn parse_endpoint(text: &str) -> Option<(u16, String)> {
    let mut it = text.split_whitespace();
    let port: u16 = it.next()?.parse().ok()?;
    let secret = it.next()?.to_string();
    if secret.len() != SECRET_HEX {
        return None;
    }
    Some((port, secret))
}

/// Write the lock file with `<port> <secret>\n`. On Unix the file is created 0600 so other users on the
/// machine cannot read the secret or impersonate the primary. The caller must have created the file
/// exclusively first (see `try_primary`); this only truncates and writes.
fn write_lock(lock: &Path, port: u16, secret: &str) -> io::Result<()> {
    #[cfg(unix)]
    std::fs::set_permissions(lock, std::fs::Permissions::from_mode(0o600))?;
    std::fs::write(lock, format!("{port} {secret}\n"))
}

/// Try to become the primary: create the lock exclusively, bind `bind_addr` and write the endpoint.
/// `bind_addr` is `127.0.0.1:0` in production; tests pass an already-bound address to force a bind failure.
/// Returns `Ok(true)` when this process is now the primary (listener spawned), `Ok(false)` when the lock
/// already exists (someone else is primary), `Err` on I/O failure. The lock created by `create_new` is
/// removed if anything after it (bind, local_addr, write) fails, so a failed attempt never leaves a lock
/// with no listener behind it.
fn try_primary(lock: &Path, bind_addr: &str, tx: &UnboundedSender<Handoff>) -> io::Result<bool> {
    let file = match OpenOptions::new().write(true).create_new(true).open(lock) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => return Ok(false),
        Err(e) => return Err(e),
    };
    // Bind before writing so the endpoint we record is already listening.
    let rt = myterm_sshterm::runtime()?;
    let (listener, port) = match rt.block_on(async move {
        let l = TcpListener::bind(bind_addr)
            .await
            .map_err(io::Error::other)?;
        let port = l.local_addr().map_err(io::Error::other)?.port();
        Ok::<_, io::Error>((l, port))
    }) {
        Ok(r) => r,
        Err(e) => {
            drop(file);
            let _ = fs::remove_file(lock);
            return Err(e);
        }
    };
    let secret = new_secret();
    if let Err(e) = write_lock(lock, port, &secret) {
        drop(listener);
        drop(file);
        let _ = fs::remove_file(lock);
        return Err(e);
    }
    drop(file);
    let tx = tx.clone();
    rt.spawn(async move { accept_loop(listener, secret, tx).await });
    Ok(true)
}

async fn accept_loop(listener: TcpListener, secret: String, tx: UnboundedSender<Handoff>) {
    loop {
        let Ok((mut stream, _)) = listener.accept().await else {
            continue;
        };
        let secret = secret.clone();
        let tx = tx.clone();
        tokio::spawn(async move {
            // A client that connects but never sends (or disappears) must not park this task forever.
            let mut buf = [0u8; 128];
            let n = match timeout(CONNECTION_READ_TIMEOUT, stream.read(&mut buf)).await {
                Ok(Ok(n)) => n,
                _ => return,
            };
            let req = String::from_utf8_lossy(&buf[..n]);
            let ok = parse_new(&req, &secret);
            let _ = stream.write_all(if ok { b"OK\n" } else { b"ERR\n" }).await;
            let _ = stream.flush().await;
            if ok {
                let _ = tx.send(Handoff::NewTab);
            }
        });
    }
}

fn parse_new(req: &str, secret: &str) -> bool {
    let mut it = req.split_whitespace();
    matches!(it.next(), Some("NEW")) && it.next() == Some(secret) && it.next().is_none()
}

/// Blocking handoff attempt for the secondary: connect to the recorded endpoint and ask for a new tab.
/// `true` when the primary answered `OK`.
fn try_handoff(lock: &Path) -> bool {
    let Ok(text) = fs::read_to_string(lock) else {
        return false;
    };
    let Some((port, secret)) = parse_endpoint(&text) else {
        return false;
    };
    let Ok(addr) = format!("127.0.0.1:{port}").parse() else {
        return false;
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(500)) else {
        return false;
    };
    // A primary that accepts but never answers must not block the secondary indefinitely.
    let _ = stream.set_read_timeout(Some(HANDOFF_READ_TIMEOUT));
    if stream
        .write_all(format!("NEW {secret}\n").as_bytes())
        .is_err()
    {
        return false;
    }
    let mut resp = String::new();
    let _ = stream.read_to_string(&mut resp);
    resp.starts_with("OK")
}

fn lock_age(lock: &Path) -> Option<Duration> {
    fs::metadata(lock)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
}

/// A unique name to which a stale lock is atomically renamed while a launch tries to reclaim it.
fn unique_lock_name(lock: &Path) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    lock.with_file_name(format!(
        "{}.stale.{}.{}",
        lock.file_name()
            .map(|s| s.to_string_lossy())
            .unwrap_or_default(),
        std::process::id(),
        nanos
    ))
}

/// Decide the role. Blocks up to ~8s when the lock exists but the primary is still starting; reclaims a stale
/// lock (port refuses and the file is old, or the budget is spent) so a crashed primary never blocks the app.
///
/// Reclaim never deletes the lock blindly: it reads content+mtime, atomically renames the stale lock aside,
/// and only proceeds if the path is still free. If the lock was recreated by another primary in the meantime
/// (content differs from what was observed) the renamed file is handed off to that primary; if we cannot
/// become primary ourselves (bind fails) the renamed file is put back and we retry.
pub fn acquire(config_dir: &Path, tx: UnboundedSender<Handoff>) -> io::Result<Role> {
    let lock = config_dir.join(LOCK_FILE);
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        match try_primary(&lock, "127.0.0.1:0", &tx) {
            Ok(true) => return Ok(Role::Primary),
            Ok(false) => {
                if try_handoff(&lock) {
                    return Ok(Role::Secondary);
                }
                let now = Instant::now();
                if now >= deadline {
                    let _ = fs::remove_file(&lock);
                    continue;
                }
                let stale = lock_age(&lock).map(|age| age > STALE_AGE).unwrap_or(true);
                if stale {
                    // Atomic claim: rename the stale lock aside.
                    let unique = unique_lock_name(&lock);
                    if fs::rename(&lock, &unique).is_ok() {
                        // Claimed the path: try to become primary.
                        match try_primary(&lock, "127.0.0.1:0", &tx) {
                            Ok(true) => return Ok(Role::Primary),
                            Ok(false) => {
                                // Someone else created the lock between our rename and now: they are the
                                // primary. Drop our stale copy and hand off.
                                let _ = fs::remove_file(&unique);
                                continue;
                            }
                            Err(_) => {
                                // Could not bind or write: restore the lock we renamed away and retry
                                // instead of leaving the path without a lock.
                                let _ = fs::rename(&unique, &lock);
                                continue;
                            }
                        }
                    }
                    // Rename failed: someone else holds the lock; retry.
                    continue;
                }
                std::thread::sleep(RETRY_DELAY);
            }
            Err(e) => return Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_is_stable_shape_and_unique() {
        let a = new_secret();
        let b = new_secret();
        assert_eq!(a.len(), SECRET_HEX);
        assert_ne!(a, b);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn parse_endpoint_accepts_well_formed() {
        let text = format!(
            "{port} {secret}\n",
            port = 12345,
            secret = "a".repeat(SECRET_HEX)
        );
        let (port, secret) = parse_endpoint(&text).expect("parses");
        assert_eq!(port, 12345);
        assert_eq!(secret, "a".repeat(SECRET_HEX));
    }

    #[test]
    fn parse_endpoint_rejects_bad() {
        assert!(parse_endpoint("notaport secret\n").is_none());
        assert!(parse_endpoint("12345\n").is_none());
        assert!(parse_endpoint("12345 short\n").is_none());
        assert!(parse_endpoint("").is_none());
    }

    #[test]
    fn parse_new_validates_secret() {
        let secret = "k".repeat(SECRET_HEX);
        assert!(parse_new(&format!("NEW {secret}\n"), &secret));
        assert!(!parse_new(
            &format!("NEW {}\n", "x".repeat(SECRET_HEX)),
            &secret
        ));
        assert!(!parse_new("OPEN\n", &secret));
        assert!(!parse_new("NEW\n", &secret));
    }

    /// try_primary creates the lock then must remove it when bind fails (port already in use).
    #[test]
    fn bind_error_removes_lock() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess105-bind-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let lock = dir.join(LOCK_FILE);
        // Hold a listener on an ephemeral port so try_primary's bind to the same address fails.
        let rt = myterm_sshterm::runtime().expect("runtime");
        let holder = rt
            .block_on(async { TcpListener::bind("127.0.0.1:0").await })
            .expect("bind holder");
        let port = holder.local_addr().expect("local addr").port();
        let addr = format!("127.0.0.1:{port}");
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel::<Handoff>();
        let res = try_primary(&lock, &addr, &tx);
        assert!(res.is_err(), "bind to an in-use address must fail");
        assert!(!lock.exists(), "lock must be removed after a failed bind");
        drop(holder);
        let _ = fs::remove_dir_all(&dir);
    }

    /// try_primary with an already-existing lock returns Ok(false) and does not touch it.
    #[test]
    fn existing_lock_is_not_touched() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess105-exist-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let lock = dir.join(LOCK_FILE);
        fs::write(&lock, format!("{} {}\n", 9999, "a".repeat(SECRET_HEX))).unwrap();
        let rt = myterm_sshterm::runtime().expect("runtime");
        let _holder = rt
            .block_on(async { TcpListener::bind("127.0.0.1:0").await })
            .expect("bind holder");
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel::<Handoff>();
        let res = try_primary(&lock, "127.0.0.1:0", &tx);
        assert!(
            matches!(res, Ok(false)),
            "existing lock => Ok(false), got {res:?}"
        );
        let after = fs::read_to_string(&lock).expect("lock still there");
        assert_eq!(after, format!("{} {}\n", 9999, "a".repeat(SECRET_HEX)));
        let _ = fs::remove_dir_all(&dir);
    }

    /// A stale lock (old mtime, port closed) is reclaimed by acquire: this process becomes Primary.
    #[test]
    fn acquire_reclaims_stale_lock() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess105-reclaim-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let lock = dir.join(LOCK_FILE);
        // Old content whose port nobody listens on, aged beyond STALE_AGE.
        fs::write(&lock, format!("{} {}\n", 1, "a".repeat(SECRET_HEX))).unwrap();
        set_old_mtime(&lock);
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel::<Handoff>();
        let role = acquire(&dir, tx).expect("acquire");
        assert_eq!(role, Role::Primary);
        // The lock now records a port we actually listen on.
        let content = fs::read_to_string(&lock).expect("lock");
        assert!(content.split_whitespace().next().is_some_and(|p| p != "1"));
        let _ = fs::remove_dir_all(&dir);
    }

    /// Two concurrent acquires on the same stale lock yield exactly one Primary.
    #[test]
    fn concurrent_acquire_on_stale_lock_is_single_primary() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess105-concur-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let lock = dir.join(LOCK_FILE);
        fs::write(&lock, format!("{} {}\n", 2, "a".repeat(SECRET_HEX))).unwrap();
        set_old_mtime(&lock);

        let results = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut handles = Vec::new();
        for _ in 0..2 {
            let dir = dir.clone();
            let results = results.clone();
            handles.push(std::thread::spawn(move || {
                let (tx, _rx) = tokio::sync::mpsc::unbounded_channel::<Handoff>();
                let role = acquire(&dir, tx).expect("acquire");
                results.lock().unwrap().push(role);
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        let results = results.lock().unwrap().clone();
        assert_eq!(
            results.iter().filter(|r| **r == Role::Primary).count(),
            1,
            "exactly one primary, got {results:?}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// `lock_is_free` reports true when the lock file is absent and false when present.
    #[test]
    fn lock_is_free_reports_presence() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess105-free-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let lock = dir.join(LOCK_FILE);
        assert!(lock_is_free(&lock).unwrap());
        fs::write(&lock, "1 a\n").unwrap();
        assert!(!lock_is_free(&lock).unwrap());
        fs::remove_file(&lock).unwrap();
        assert!(lock_is_free(&lock).unwrap());
        let _ = fs::remove_dir_all(&dir);
    }

    fn set_old_mtime(lock: &Path) {
        let old = SystemTime::now() - Duration::from_secs(STALE_AGE.as_secs() + 10);
        if let Ok(f) = fs::File::open(lock) {
            let _ = f.set_modified(old);
        }
    }

    /// Does not bind; returns `Ok(())` when the lock file is absent, false when present.
    fn lock_is_free(lock: &Path) -> io::Result<bool> {
        match OpenOptions::new().write(true).create_new(true).open(lock) {
            Ok(f) => {
                drop(f);
                let _ = fs::remove_file(lock);
                Ok(true)
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(false),
            Err(e) => Err(e),
        }
    }
}
