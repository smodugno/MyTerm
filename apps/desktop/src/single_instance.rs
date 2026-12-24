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

use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc::UnboundedSender;

/// What the primary should do when a handoff request arrives.
#[derive(Debug)]
pub enum Handoff {
    NewTab,
}

const LOCK_FILE: &str = "single-instance.lock";
const RETRY_DELAY: Duration = Duration::from_millis(50);
const STALE_AGE: Duration = Duration::from_secs(20);
const SECRET_HEX: usize = 32;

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

fn write_lock(lock: &Path, port: u16, secret: &str) -> io::Result<()> {
    std::fs::write(lock, format!("{port} {secret}\n"))
}

/// Try to become the primary: create the lock exclusively, bind a loopback port and write the endpoint.
/// Returns `Ok(true)` when this process is now the primary (listener spawned), `Ok(false)` when the lock
/// already exists (someone else is primary), `Err` on I/O failure.
fn try_primary(lock: &Path, tx: &UnboundedSender<Handoff>) -> io::Result<bool> {
    let file = match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(lock)
    {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => return Ok(false),
        Err(e) => return Err(e),
    };
    // Bind before writing so the endpoint we record is already listening; if the bind fails we drop the lock.
    let rt = myterm_sshterm::runtime()?;
    let (listener, port) = rt.block_on(async move {
        let l = TcpListener::bind("127.0.0.1:0")
            .await
            .map_err(io::Error::other)?;
        let port = l.local_addr().map_err(io::Error::other)?.port();
        Ok::<_, io::Error>((l, port))
    })?;
    let secret = new_secret();
    if let Err(e) = write_lock(lock, port, &secret) {
        drop(listener);
        let _ = std::fs::remove_file(lock);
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
            let mut buf = [0u8; 128];
            let Ok(n) = stream.read(&mut buf).await else {
                return;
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
    let Ok(text) = std::fs::read_to_string(lock) else {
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
    std::fs::metadata(lock)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
}

/// Decide the role. Blocks up to ~8s when the lock exists but the primary is still starting; reclaims a stale
/// lock (port refuses and the file is old, or the budget is spent) so a crashed primary never blocks the app.
pub fn acquire(config_dir: &Path, tx: UnboundedSender<Handoff>) -> io::Result<Role> {
    let lock = config_dir.join(LOCK_FILE);
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        match try_primary(&lock, &tx) {
            Ok(true) => return Ok(Role::Primary),
            Ok(false) => {
                if try_handoff(&lock) {
                    return Ok(Role::Secondary);
                }
                let stale = match lock_age(&lock) {
                    Some(age) => age > STALE_AGE,
                    None => true,
                };
                if stale || Instant::now() >= deadline {
                    let _ = std::fs::remove_file(&lock);
                    continue;
                }
                std::thread::sleep(RETRY_DELAY);
            }
            Err(e) => return Err(e),
        }
    }
}

/// Unused helper kept for symmetry/tests: does not bind; returns `Ok(())` when the lock file is absent.
#[allow(dead_code)]
fn lock_is_free(lock: &Path) -> io::Result<bool> {
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(lock)
    {
        Ok(f) => {
            drop(f);
            let _ = std::fs::remove_file(lock);
            Ok(true)
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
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

    #[test]
    fn lock_is_free_and_reclaim() {
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess105-lock-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let lock = dir.join(LOCK_FILE);
        assert!(lock_is_free(&lock).unwrap());
        // Occupy it, then it is not free; remove and it is free again.
        std::fs::write(&lock, "1 a\n").unwrap();
        assert!(!lock_is_free(&lock).unwrap());
        std::fs::remove_file(&lock).unwrap();
        assert!(lock_is_free(&lock).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn acquire_primary_then_secondary() {
        // A real primary on a temp config folder; a second acquire in the same process must report Secondary
        // and hand off (the listener opens a new tab on the channel, which the test drains).
        let dir = std::env::temp_dir().join(format!(
            "MyTerm-sess105-acquire-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Handoff>();
        let first = acquire(&dir, tx.clone()).expect("primary");
        assert_eq!(first, Role::Primary);

        // A second acquire in this same process sees the lock and should hand off. The listener binds an
        // ephemeral loopback port, so a second TcpListener would fail; simulate by calling acquire again
        // with the same folder.
        let second = acquire(&dir, tx).expect("secondary handoff");
        assert_eq!(second, Role::Secondary);
        // The primary received the handoff request (poll: the accept loop runs on the async runtime).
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

        let _ = std::fs::remove_dir_all(&dir);
    }
}
