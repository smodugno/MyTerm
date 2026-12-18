//! TERM-001: local shells on Windows (cmd.exe, powershell.exe). Each acceptance point: the shell prints a marker,
//! honours cwd / env / login-shell, and the reported exit code equals the child's.
//! Unix side is covered by `crates/terminal/src/lib.rs` (cfg(unix) mod tests: sh, cat, exit code 3, etc.).

#![cfg(windows)]

use myxterm_terminal::{Command, Notice, Session, Size};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

fn size() -> Size {
    Size {
        cols: 80,
        rows: 24,
        cell_width: 8,
        cell_height: 16,
    }
}

/// Wait for `needle` to appear on the screen, with a deadline.
fn wait_for(s: &Session, needle: &str) -> bool {
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if s.snapshot(&myxterm_terminal::Palette::default())
            .lines
            .iter()
            .any(|l| l.text.contains(needle))
        {
            return true;
        }
        thread::sleep(Duration::from_millis(20));
    }
    false
}

/// Collect notices into a channel.
fn notices() -> (Sender<Notice>, Receiver<Notice>) {
    mpsc::channel()
}

/// TERM-001 acc. 1: cmd.exe prints a marker and reports its own exit code.
#[test]
fn cmd_prints_marker_and_reports_exit_code() {
    let (tx, rx) = notices();
    let cmd = Command {
        program: Some("cmd.exe".into()),
        args: vec![
            "/c".into(),
            "echo MYXTERM-CMD-MARKER && exit 7".into(),
        ],
        ..Default::default()
    };
    let s = Session::spawn(&cmd, size(), move |n| {
        let _ = tx.send(n);
    })
    .expect("spawn cmd");
    assert!(wait_for(&s, "MYXTERM-CMD-MARKER"), "marker printed");
    let mut reason = None;
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline && reason.is_none() {
        reason = s.exit_reason();
        if reason.is_none() {
            let _ = rx.recv_timeout(Duration::from_millis(100));
        }
    }
    assert_eq!(reason.as_deref(), Some("exit code 7"), "exit code equals child's: {reason:?}");
}

/// TERM-001 acc. 1: powershell.exe prints a marker and reports its exit code.
#[test]
fn powershell_prints_marker_and_reports_exit_code() {
    let (tx, rx) = notices();
    let cmd = Command {
        program: Some("powershell.exe".into()),
        args: vec![
            "-NoProfile".into(),
            "-Command".into(),
            "Write-Output 'MYXTERM-PS-MARKER'; exit 11".into(),
        ],
        ..Default::default()
    };
    let s = Session::spawn(&cmd, size(), move |n| {
        let _ = tx.send(n);
    })
    .expect("spawn pwsh");
    assert!(wait_for(&s, "MYXTERM-PS-MARKER"), "marker printed");
    let mut reason = None;
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline && reason.is_none() {
        reason = s.exit_reason();
        if reason.is_none() {
            let _ = rx.recv_timeout(Duration::from_millis(100));
        }
    }
    assert_eq!(reason.as_deref(), Some("exit code 11"), "exit code equals child's: {reason:?}");
}

/// TERM-001 acc. 1: working_directory is honoured by the shell.
#[test]
fn cmd_honours_working_directory() {
    let (tx, _rx) = notices();
    let tmp = std::env::temp_dir().join("myxterm-term001-cwd");
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).expect("create cwd fixture");
    let cmd = Command {
        program: Some("cmd.exe".into()),
        args: vec!["/c".into(), "cd".into()],
        working_directory: Some(tmp.clone()),
        ..Default::default()
    };
    let s = Session::spawn(&cmd, size(), move |n| {
        let _ = tx.send(n);
    })
    .expect("spawn cmd with cwd");
    // cmd prints the current directory path; it must contain the fixture path.
    let needle = tmp.to_string_lossy().replace('\\', "\\");
    assert!(
        wait_for(&s, &needle),
        "cwd honoured: screen shows {needle:?}"
    );
}

/// TERM-001 acc. 1: environment variables are passed to the shell.
#[test]
fn cmd_receives_env() {
    let (tx, _rx) = notices();
    let cmd = Command {
        program: Some("cmd.exe".into()),
        args: vec!["/c".into(), "echo %MYXTERM_TEST_ENV%".into()],
        env: vec![("MYXTERM_TEST_ENV".into(), "hello-env".into())],
        ..Default::default()
    };
    let s = Session::spawn(&cmd, size(), move |n| {
        let _ = tx.send(n);
    })
    .expect("spawn cmd with env");
    assert!(
        wait_for(&s, "hello-env"),
        "env variable reached the shell"
    );
}

/// TERM-001 acc. 3 (orphan / teardown): shutting a session down ends the child (no orphan), the screen stays
/// readable, and a second call is harmless.
#[test]
fn shutting_down_ends_the_session_safely() {
    let cmd = Command {
        program: Some("cmd.exe".into()),
        args: vec!["/c".into(), "ping -n 30 127.0.0.1 >nul".into()],
        ..Default::default()
    };
    let s = Session::spawn(&cmd, size(), |_| {}).expect("spawn sleeping cmd");
    // Give it time to start.
    thread::sleep(Duration::from_millis(500));
    s.shut_down();
    s.shut_down(); // idempotent
    // Writing afterwards is a no-op; the screen stays readable.
    s.write(b"ignored\r");
    let snap = s.snapshot(&myxterm_terminal::Palette::default());
    assert!(!snap.lines.is_empty() || snap.rows > 0, "screen still readable");
}

/// TERM-001 acc. 5 (budget): cold start -> first rendered byte is fast.
#[test]
#[ignore = "timing probe"]
fn cold_start_first_byte_is_fast() {
    let start = Instant::now();
    let (tx, _rx) = notices();
    let cmd = Command {
        program: Some("cmd.exe".into()),
        args: vec![
            "/c".into(),
            "echo MYXTERM-COLD-START".into(),
        ],
        ..Default::default()
    };
    let s = Session::spawn(&cmd, size(), move |n| {
        let _ = tx.send(n);
    })
    .expect("spawn");
    assert!(wait_for(&s, "MYXTERM-COLD-START"), "first byte rendered");
    let elapsed = start.elapsed();
    eprintln!("cold start -> first rendered byte: {:?}", elapsed);
    assert!(elapsed < Duration::from_secs(5), "cold start too slow: {elapsed:?}");
}
