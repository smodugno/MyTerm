//! TERM-011 / TERM-014 / TERM-005 on Windows: real ConPTY integration tests.
//!
//! Launches a genuine Windows shell (cmd.exe / powershell.exe) inside a ConPTY created with
//! `CreatePseudoConsole`, feeds its output through an observer chain (OSC 7 watcher → session logging → cold tier
//! capture), and verifies the results on raw bytes from a live ConPTY.
//!
//! Runs only on Windows (`#[cfg(windows)]`).

#![cfg(windows)]

use myterm_terminal::{CwdSlot, Osc7Watcher, cold_tier::ColdTier};
use myterm_win_conpty::{ConptySession, Observer, Verdict};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Inner observer state, shared behind Arc<Mutex> so the test can read it after the session moves the observer.
struct ChainInner {
    osc7: Osc7Watcher,
    sink: Mutex<Vec<u8>>,
    cold: Mutex<ColdTier>,
}

/// Observer: OSC 7 watcher + byte sink (logging) + cold tier capture.
#[derive(Clone)]
struct Chain(Arc<Mutex<ChainInner>>);

impl Chain {
    fn new() -> (Self, Arc<CwdSlot>) {
        let slot = CwdSlot::new();
        let wake = Arc::new(|| {});
        (
            Self(Arc::new(Mutex::new(ChainInner {
                osc7: Osc7Watcher::new(slot.clone(), wake),
                sink: Mutex::new(Vec::new()),
                cold: Mutex::new(ColdTier::new(usize::MAX)),
            }))),
            slot,
        )
    }
}

impl Observer for Chain {
    fn observe(&mut self, bytes: &mut [u8]) -> Verdict {
        let mut inner = self.0.lock().unwrap();
        // Cold tier capture first (on raw bytes).
        {
            let mut cold = inner.cold.lock().unwrap();
            let text = std::str::from_utf8(bytes).unwrap_or("");
            let lines: Vec<String> = text
                .split_inclusive('\n')
                .map(|l| l.trim_end_matches('\r').to_string())
                .filter(|l| !l.is_empty())
                .collect();
            if !lines.is_empty() {
                cold.push(lines);
            }
        }
        // Byte sink (logging): record every byte.
        inner.sink.lock().unwrap().extend_from_slice(bytes);
        // OSC 7 watcher.
        inner.osc7.observe(bytes);
        Verdict::Pass(bytes.len())
    }

    fn consumed(&mut self) {}
}

/// Read all available output from the session until it has been quiet for a while (a ConPTY does not signal EOF
/// when the child exits, so waiting for EOF would make every test wait for the deadline).
fn read_all(session: &mut ConptySession<Chain>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut buf = [0u8; 65536];
    let deadline = Instant::now() + Duration::from_secs(20);
    let idle = Duration::from_millis(750);
    let mut last_progress = Instant::now();
    loop {
        if Instant::now() > deadline {
            break;
        }
        match session.read_output(&mut buf) {
            Ok(0) => break, // EOF
            Ok(n) => {
                out.extend_from_slice(&buf[..n]);
                last_progress = Instant::now();
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if last_progress.elapsed() >= idle {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => break,
        }
    }
    out
}

/// Launch a command that exits quickly, return its raw output.
#[allow(dead_code)]
fn run_cmd(session: &mut ConptySession<Chain>, cmdline: &str) -> Vec<u8> {
    if !cmdline.is_empty() {
        session.write_input(cmdline.as_bytes()).unwrap();
        session.write_input(b"\r").unwrap();
    }
    read_all(session)
}

#[test]
fn conpty_osc7_is_detected_on_real_shell() {
    let (chain, slot) = Chain::new();
    let mut session = ConptySession::new(
        "powershell.exe -NoProfile -Command \"[char]27 + ']7;file://localhost/C:/Users/test' + [char]7 | Write-Host -NoNewline\"",
        None,
        chain.clone(),
    ).expect("conpty spawn");

    let _output = read_all(&mut session);

    // Under load the report can arrive after read_all's quiet window: keep draining the session and polling the
    // slot until the report arrives or the deadline expires.
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut buf = [0u8; 65536];
    let latest = loop {
        if let Some(wd) = slot.latest() {
            break Some(wd);
        }
        if Instant::now() >= deadline {
            break None;
        }
        match session.read_output(&mut buf) {
            Ok(0) => break slot.latest(), // EOF
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => break slot.latest(),
        }
    };

    let wd = latest.expect("OSC 7 report should be detected");
    assert_eq!(wd.host, "localhost");
    assert!(
        wd.path.contains("Users"),
        "path should contain Users: {wd:?}"
    );
}

#[test]
fn conpty_logging_captures_all_bytes() {
    let (chain, _slot) = Chain::new();
    let mut session = ConptySession::new(
        "cmd.exe /c echo MyTerm-CONPTY-LOG-TEST",
        None,
        chain.clone(),
    )
    .expect("conpty spawn");

    let _output = read_all(&mut session);
    let sink = {
        let inner = chain.0.lock().unwrap();
        std::mem::take(&mut *inner.sink.lock().unwrap())
    };
    let marker = b"MyTerm-CONPTY-LOG-TEST\r\n";
    assert!(
        sink.windows(marker.len()).any(|w| w == marker),
        "logged bytes should contain the marker: {:?}",
        String::from_utf8_lossy(&sink)
    );
}

#[test]
fn conpty_cold_tier_captures_lines() {
    let (chain, _slot) = Chain::new();
    let mut session = ConptySession::new(
        "cmd.exe /c (for /L %i in (1,1,20) do @echo cold-tier-line-%i)",
        None,
        chain.clone(),
    )
    .expect("conpty spawn");

    let _output = read_all(&mut session);

    // Under load the lines can arrive after read_all's quiet window: keep draining the session and polling the
    // cold tier until it has the 20 lines or the deadline expires.
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut buf = [0u8; 65536];
    loop {
        {
            let inner = chain.0.lock().unwrap();
            if inner.cold.lock().unwrap().stats().lines >= 20 {
                break;
            }
        }
        if Instant::now() >= deadline {
            break;
        }
        match session.read_output(&mut buf) {
            Ok(0) => break, // EOF
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => break,
        }
    }

    let stats = {
        let inner = chain.0.lock().unwrap();
        inner.cold.lock().unwrap().stats()
    };
    assert!(
        stats.lines >= 20,
        "cold tier should have captured at least 20 lines, got {stats:?}"
    );
    let first = {
        let inner = chain.0.lock().unwrap();
        inner.cold.lock().unwrap().get(0)
    };
    assert!(first.is_some(), "first cold-tier line should be readable");
}
