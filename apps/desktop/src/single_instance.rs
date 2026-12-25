//! APP-105: one instance per profile (config folder); a second launch hands off to the primary and exits.
//!
//! The primary creates `<config>/single-instance.lock` and opens it for read+write with a read-only share
//! (Windows: `FILE_SHARE_READ`); a second process cannot open it for write, so it detects the primary and
//! hands off. While it holds the handle it binds a loopback TCP port and writes `<port> <secret>\n` into the
//! lock file. A second launch tries to open it for write; if that is refused the primary is alive, so it
//! reads the endpoint, connects and sends `NEW <secret>\n`. The primary answers `OK` and raises a new-tab
//! request on the UI channel, then the second process exits.
//!
//! The lock is never deleted or renamed: it is held by an open file handle, and the OS releases it when the
//! primary crashes. A second launch that cannot reach a primary within the budget gets a clear error instead
//! of becoming a second primary.
//!
//! Minimal scope (ARCH-001): one instance per profile, second launch opens a new tab. No CLI session passing.
//!
//! On Unix the lock file is created with 0600 permissions and locked with an advisory `try_lock` that lives
//! while the primary's handle is open (see `try_primary`).

use std::any::Any;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// FILE_SHARE_READ (0x00000001) on Windows; not re-exported by std.
#[cfg(windows)]
const FILE_SHARE_READ: u32 = 0x0000_0001;
/// FILE_SHARE_WRITE (0x00000002) on Windows; not re-exported by std.
#[cfg(windows)]
const FILE_SHARE_WRITE: u32 = 0x0000_0002;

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
const SECRET_HEX: usize = 32;
const HANDOFF_READ_TIMEOUT: Duration = Duration::from_millis(500);
const CONNECTION_READ_TIMEOUT: Duration = Duration::from_secs(2);
/// How long a second launch waits for a live primary before giving up with an error.
const ACQUIRE_BUDGET: Duration = Duration::from_secs(8);

static SECRET_COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Outcome of the single-instance decision for this process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// This process is the primary: the listener is running, keep the UI open.
    Primary,
    /// Handed off to a running primary; this process should exit.
    Secondary,
}

/// Result of `acquire`. The primary holds the OS lock via `lock` (kept alive for the process lifetime;
/// dropping it releases the lock). The secondary holds nothing.
pub struct Acquired {
    pub role: Role,
    /// Exclusive OS file lock guard (primary only). Must stay alive; dropping releases the lock.
    pub lock: Option<Box<dyn Any + Send>>,
}

impl std::fmt::Debug for Acquired {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Acquired")
            .field("role", &self.role)
            .field("lock", &self.lock.is_some())
            .finish()
    }
}

/// A random per-launch secret (hex). Not cryptographically strong, but the lock file lives in the per-user
/// config folder, so it only needs to stop casual port guessing, not another user (who cannot read it).
fn new_secret() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id() as u128;
    let counter = SECRET_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed) as u128;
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

/// Open the lock file the primary holds. On Windows the handle is opened with `FILE_SHARE_READ` only: other
/// processes may open it read-only (to read the endpoint) but not for write, so a second process cannot steal
/// the primary role. `try_lock` is not relied on because it does not exclude a second handle on Windows.
fn primary_open(lock: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.create(true).read(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(FILE_SHARE_READ);
    }
    options.open(lock)
}

/// Open the lock file read-only, used to read the endpoint for handoff. On Windows share mode is READ|WRITE
/// so the primary's write handle does not block it (the secondary never writes through this handle).
fn read_only_open(lock: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE);
    }
    options.open(lock)
}

/// Try to become the primary: open/create the lock file, take an exclusive OS lock, bind a loopback port,
/// write the endpoint, and spawn the accept loop.
///
/// Returns `Ok(Some(guard))` when this process is now the primary (guard holds the OS lock), `Ok(None)` when
/// the lock is already held by another process, `Err` on I/O failure. The lock file is never deleted: a
/// failed attempt simply drops its handles and leaves the file for the next launch.
fn try_primary(
    lock: &Path,
    tx: &UnboundedSender<Handoff>,
) -> io::Result<Option<Box<dyn Any + Send>>> {
    let mut file = match primary_open(lock) {
        Ok(f) => f,
        // On Windows, opening for write while the primary holds the handle (read-only share or a write
        // handle) fails with ERROR_SHARING_VIOLATION (32) or ERROR_LOCK_VIOLATION (33): another process
        // is the primary. On Unix, see try_lock.
        Err(e) if e.raw_os_error() == Some(33) || e.raw_os_error() == Some(32) => return Ok(None),
        Err(e) => return Err(e),
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(unix)]
    match file.try_lock() {
        Ok(guard) => {
            // Bind before writing so the endpoint we record is already listening.
            let rt = myterm_sshterm::runtime()?;
            let (listener, port) = rt.block_on(async move {
                let l = TcpListener::bind("127.0.0.1:0")
                    .await
                    .map_err(io::Error::other)?;
                let port = l.local_addr().map_err(io::Error::other)?.port();
                Ok::<_, io::Error>((l, port))
            })?;
            let secret = new_secret();
            file.set_len(0)?;
            file.write_all(format!("{port} {secret}\n").as_bytes())?;
            let tx = tx.clone();
            rt.spawn(async move { accept_loop(listener, secret, tx).await });
            Ok(Some(Box::new((file, guard))))
        }
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(e) => Err(io::Error::from(e)),
    }
    #[cfg(windows)]
    {
        // Bind before writing so the endpoint we record is already listening.
        let rt = myterm_sshterm::runtime()?;
        let (listener, port) = rt.block_on(async move {
            let l = TcpListener::bind("127.0.0.1:0")
                .await
                .map_err(io::Error::other)?;
            let port = l.local_addr().map_err(io::Error::other)?.port();
            Ok::<_, io::Error>((l, port))
        })?;
        let secret = new_secret();
        file.set_len(0)?;
        file.write_all(format!("{port} {secret}\n").as_bytes())?;
        let tx = tx.clone();
        rt.spawn(async move { accept_loop(listener, secret, tx).await });
        Ok(Some(Box::new(file)))
    }
}

/// Blocking handoff attempt for the secondary: connect to the recorded endpoint and ask for a new tab.
/// `true` when the primary answered `OK`.
fn try_handoff(lock: &Path) -> bool {
    let Ok(mut file) = read_only_open(lock) else {
        return false;
    };
    let mut text = String::new();
    if file.read_to_string(&mut text).is_err() {
        return false;
    }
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

async fn accept_loop(listener: TcpListener, secret: String, tx: UnboundedSender<Handoff>) {
    loop {
        let Ok((mut stream, _)) = listener.accept().await else {
            continue;
        };
        let secret = secret.clone();
        let tx = tx.clone();
        tokio::spawn(async move {
            // Read until '\n' or timeout: a request split across two TCP packets must not fail.
            let mut buf = Vec::new();
            let mut tmp = [0u8; 128];
            loop {
                match timeout(CONNECTION_READ_TIMEOUT, stream.read(&mut tmp)).await {
                    Ok(Ok(0)) => return, // connection closed before a full request
                    Ok(Ok(n)) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if buf.contains(&b'\n') {
                            break;
                        }
                    }
                    _ => return, // timeout or read error
                }
            }
            let req = String::from_utf8_lossy(&buf);
            let ok = parse_new(req.trim_end(), &secret);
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

/// Decide the role with the given budget. Tries to take the exclusive OS lock; if it is held by another
/// process, attempts handoff and retries until the budget expires. If no primary answers within the budget,
/// returns an error instead of becoming a second primary. The lock file is never deleted or renamed: a
/// crashed primary releases it automatically via the OS.
fn acquire_with_budget(
    config_dir: &Path,
    tx: UnboundedSender<Handoff>,
    budget: Duration,
) -> io::Result<Acquired> {
    let lock = config_dir.join(LOCK_FILE);
    let deadline = Instant::now() + budget;
    loop {
        match try_primary(&lock, &tx)? {
            Some(guard) => {
                return Ok(Acquired {
                    role: Role::Primary,
                    lock: Some(guard),
                });
            }
            None => {
                // Lock is held by another process: try to hand off to it.
                if try_handoff(&lock) {
                    return Ok(Acquired {
                        role: Role::Secondary,
                        lock: None,
                    });
                }
                if Instant::now() >= deadline {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "no primary answered the handoff within the budget",
                    ));
                }
                std::thread::sleep(RETRY_DELAY);
            }
        }
    }
}

/// Decide the role. Tries to take the exclusive OS lock; if it is held by another process, attempts handoff
/// and retries for up to ~8s. If no primary answers within the budget, returns an error instead of becoming
/// a second primary. The lock file is never deleted or renamed: a crashed primary releases it via the OS.
pub fn acquire(config_dir: &Path, tx: UnboundedSender<Handoff>) -> io::Result<Acquired> {
    acquire_with_budget(config_dir, tx, ACQUIRE_BUDGET)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    static DIR_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    /// Unique temp directory per test, to avoid collisions between tests run in quick succession.
    fn test_dir(prefix: &str) -> PathBuf {
        let n = DIR_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        std::env::temp_dir().join(format!("MyTerm-sess105-{prefix}-{n}"))
    }

    /// Tieni un lock sul file per simulare un primary che non risponde: apre il lock file, scrive l'endpoint
    /// dato, (su Unix) prende un `try_lock` advisory, restituisce il guard tenuto vivo.
    fn hold_lock_with_endpoint(
        lock: &Path,
        endpoint: &str,
    ) -> io::Result<Option<Box<dyn Any + Send>>> {
        let mut file = primary_open(lock)?;
        file.set_len(0)?;
        file.write_all(endpoint.as_bytes())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
            let guard = file.try_lock().map_err(io::Error::from)?;
            return Ok(Some(Box::new((file, guard))));
        }
        #[cfg(windows)]
        {
            Ok(Some(Box::new(file)))
        }
    }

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

    /// The primary's read-only share blocks a secondary write-open but allows read-only (endpoint) reads.
    #[cfg(windows)]
    #[test]
    fn primary_blocks_secondary_write_but_allows_read() {
        let dir = test_dir("lockx");
        fs::create_dir_all(&dir).unwrap();
        let lock = dir.join(LOCK_FILE);
        let primary = primary_open(&lock).expect("primary opens");
        let secondary_write = {
            use std::os::windows::fs::OpenOptionsExt;
            OpenOptions::new()
                .read(true)
                .write(true)
                .share_mode(FILE_SHARE_READ)
                .open(&lock)
        };
        assert!(
            secondary_write.is_err(),
            "secondary write-open should be rejected while primary holds share READ"
        );
        read_only_open(&lock)
            .expect("secondary read-only should open while primary holds share READ");
        drop(primary);
        assert!(
            primary_open(&lock).is_ok(),
            "primary should open after previous released"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// Primary then secondary: the second acquire hands off and exits; the primary receives NewTab.
    #[test]
    fn acquire_primary_then_secondary() {
        let dir = test_dir("acquire");
        fs::create_dir_all(&dir).unwrap();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Handoff>();
        let first = acquire(&dir, tx.clone()).expect("primary");
        assert_eq!(first.role, Role::Primary);
        assert!(first.lock.is_some(), "primary holds the lock guard");

        let second = acquire(&dir, tx).expect("secondary handoff");
        assert_eq!(second.role, Role::Secondary);
        assert!(second.lock.is_none(), "secondary holds no lock");

        let mut got_msg = None;
        for _ in 0..100 {
            match rx.try_recv() {
                Ok(Handoff::NewTab) => {
                    got_msg = Some(());
                    break;
                }
                Err(_) => std::thread::sleep(Duration::from_millis(20)),
            }
        }
        assert!(got_msg.is_some(), "primary got NewTab");

        // Dropping the primary's guard releases the lock; the file remains on disk.
        drop(first.lock);
        assert!(dir.join(LOCK_FILE).exists(), "lock file still exists");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Two concurrent acquires on an existing lock yield exactly one Primary.
    #[test]
    fn concurrent_acquire_on_existing_lock_is_single_primary() {
        let dir = test_dir("concur");
        fs::create_dir_all(&dir).unwrap();
        let lock = dir.join(LOCK_FILE);
        // Pre-create an old lock with a closed port.
        fs::write(&lock, format!("{} {}\n", 1, "a".repeat(SECRET_HEX))).unwrap();

        let results = std::sync::Arc::new(std::sync::Mutex::new(Vec::<Acquired>::new()));
        let mut handles = Vec::new();
        for _ in 0..2 {
            let dir = dir.clone();
            let results = results.clone();
            handles.push(std::thread::spawn(move || {
                let (tx, _rx) = tokio::sync::mpsc::unbounded_channel::<Handoff>();
                let acquired = acquire(&dir, tx).expect("acquire");
                // Keep the Acquired (and its lock guard) alive in the shared vector: dropping it here would
                // release the lock and let the other thread become a second primary.
                results.lock().unwrap().push(acquired);
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        let results = results.lock().unwrap();
        assert_eq!(
            results.iter().filter(|r| r.role == Role::Primary).count(),
            1,
            "exactly one primary, got {results:?}"
        );
        drop(results);
        let _ = fs::remove_dir_all(&dir);
    }

    /// Primary alive but not answering handoff: the second acquire does NOT become Primary and does not
    /// touch the lock (it times out with an error after the budget).
    #[test]
    fn primary_not_answering_secondary_times_out() {
        // Hold the primary lock (read+write, share READ on Windows / try_lock advisory on Unix) with an
        // endpoint on a closed port that never answers: handoff will connect and stall, and the secondary
        // must not steal the role. Keep file and guard alive for the whole acquire.
        let dir = test_dir("timeout");
        fs::create_dir_all(&dir).unwrap();
        let lock = dir.join(LOCK_FILE);
        let _guard = hold_lock_with_endpoint(&lock, &format!("9 {}\n", "a".repeat(SECRET_HEX)))
            .expect("holder holds the lock");

        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel::<Handoff>();
        let result = acquire_with_budget(&dir, tx, Duration::from_secs(1));
        assert!(result.is_err(), "expected timeout error, got {result:?}");
        // The lock file must still exist: we never delete it.
        assert!(lock.exists(), "lock file must not be deleted");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Unix: a second handle on the same locked file must not take `try_lock` while the first holds it.
    #[cfg(unix)]
    #[test]
    fn unix_second_handle_cannot_take_try_lock() {
        let dir = test_dir("unixlock");
        fs::create_dir_all(&dir).unwrap();
        let lock = dir.join(LOCK_FILE);
        let file = primary_open(&lock).expect("first open");
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))
            .expect("perms");
        file.try_lock().expect("first try_lock");
        let f2 = primary_open(&lock).expect("second open");
        let r2 = f2.try_lock();
        assert!(
            matches!(&r2, Err(std::fs::TryLockError::WouldBlock)),
            "second handle must not take try_lock, got {r2:?}"
        );
        // `try_lock` returns no guard: the lock lives on the open handle. Closing it frees the lock.
        drop(file);
        let r3 = f2.try_lock();
        assert!(r3.is_ok(), "should take try_lock after first closed");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Lock released by a previous primary (file kept): a new acquire becomes Primary.
    #[test]
    fn released_lock_second_acquire_becomes_primary() {
        let dir = test_dir("release");
        fs::create_dir_all(&dir).unwrap();
        let lock = dir.join(LOCK_FILE);
        let first = acquire(&dir, tokio::sync::mpsc::unbounded_channel::<Handoff>().0)
            .expect("first primary");
        assert_eq!(first.role, Role::Primary);
        assert!(first.lock.is_some());
        // Releasing the guard frees the lock but keeps the file on disk.
        drop(first.lock);
        assert!(lock.exists(), "lock file still exists after release");

        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel::<Handoff>();
        let second = acquire(&dir, tx).expect("second primary");
        assert_eq!(second.role, Role::Primary);
        assert!(second.lock.is_some(), "second takes the released lock");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Empty lock file (no primary holds it): this acquire becomes Primary immediately and writes the
    /// endpoint. The lock file is never deleted.
    #[test]
    fn empty_lock_becomes_primary_immediately() {
        let dir = test_dir("empty");
        fs::create_dir_all(&dir).unwrap();
        let lock = dir.join(LOCK_FILE);
        fs::write(&lock, "").unwrap(); // no holder: primary_open succeeds and takes over

        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel::<Handoff>();
        let acquired = acquire_with_budget(&dir, tx, Duration::from_secs(1)).expect("acquire");
        assert_eq!(acquired.role, Role::Primary);
        // We now hold the lock; the file still exists with our endpoint.
        assert!(lock.exists(), "lock file still exists");
        let content = fs::read_to_string(&lock).expect("lock readable");
        assert!(
            content.split_whitespace().next().is_some(),
            "endpoint written"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// `lock_is_free` reports true when the lock file is absent and false when present.
    #[test]
    fn lock_is_free_reports_presence() {
        let dir = test_dir("free");
        fs::create_dir_all(&dir).unwrap();
        let lock = dir.join(LOCK_FILE);
        assert!(lock_is_free(&lock).unwrap());
        fs::write(&lock, "1 a\n").unwrap();
        assert!(!lock_is_free(&lock).unwrap());
        fs::remove_file(&lock).unwrap();
        assert!(lock_is_free(&lock).unwrap());
        let _ = fs::remove_dir_all(&dir);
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
