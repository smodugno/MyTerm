//! TERM-011 / TERM-014 / TERM-005 on Windows: real ConPTY integration tests.
//!
//! Launches a genuine Windows shell (cmd.exe / powershell.exe) inside a ConPTY created with
//! `CreatePseudoConsole`, feeds its output through an observer chain (OSC 7 watcher → session logging → cold tier
//! capture), and verifies the results on raw bytes from a live ConPTY.
//!
//! Runs only on Windows (`#[cfg(windows)]`).

#![cfg(windows)]

use myterm_sessionlog::{Config, Format, IfExists, Names, Timestamps};
use myterm_terminal::{
    Command, CwdSlot, Osc7Watcher, Palette, SearchOptions, Session, Size, cold_tier::ColdTier,
};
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

fn session_size(cols: u16, rows: u16) -> Size {
    Size {
        cols,
        rows,
        cell_width: 8,
        cell_height: 16,
    }
}

fn wait_for_screen(s: &Session, needle: &str) -> bool {
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if s.snapshot(&Palette::default())
            .lines
            .iter()
            .any(|l| l.text.contains(needle))
        {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

fn wait_for_bytes(seen: &Arc<Mutex<Vec<u8>>>, needle: &[u8]) -> bool {
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        {
            let guard = seen.lock().unwrap();
            if guard.windows(needle.len()).any(|w| w == needle) {
                return true;
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

/// TERM-014 on Windows: a local shell on ConPTY is observable (`set_output_sink`), and the received bytes reach
/// both log formats: plain has no ESC bytes and carries the text; raw is byte-identical to what the sink saw.
#[test]
fn conpty_local_session_logs_plain_and_raw() {
    let dir = std::env::temp_dir().join(format!("MyTerm-term014-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create log dir");
    let names = Names {
        session: "conpty".into(),
        ..Names::default()
    };
    let plain_cfg = Config {
        root: dir.clone(),
        template: "{session}.log".into(),
        format: Format::Plain,
        timestamps: Timestamps::Off,
        rotate_bytes: None,
        input_lock: None,
        if_exists: IfExists::New,
        header: false,
        resume: None,
    };
    let raw_cfg = Config {
        template: "raw-{session}.log".into(),
        format: Format::Raw,
        ..plain_cfg.clone()
    };
    let plain = myterm_sessionlog::start(plain_cfg, names.clone(), |_| {}).expect("plain logger");
    let raw = myterm_sessionlog::start(raw_cfg, names, |_| {}).expect("raw logger");
    plain.set_columns(80);
    let mut plain_tap = plain.tap();
    let mut raw_tap = raw.tap();

    let cmd = Command {
        program: Some("powershell.exe".into()),
        args: vec![
            "-NoProfile".into(),
            "-Command".into(),
            "Write-Output ([char]27 + '[31mMyTerm-LOG-RED' + [char]27 + '[0m')".into(),
        ],
        ..Default::default()
    };
    let s = Session::spawn(&cmd, session_size(80, 24), |_| {}).expect("spawn powershell");
    assert!(
        s.can_observe_output(),
        "local shells on Windows can be observed"
    );
    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen_sink = seen.clone();
    s.set_output_sink(Some(Box::new(move |b: &[u8]| {
        seen_sink.lock().unwrap().extend_from_slice(b);
        plain_tap.observe(b);
        raw_tap.observe(b);
    })))
    .expect("install output sink");

    assert!(
        wait_for_bytes(&seen, b"MyTerm-LOG-RED"),
        "sink received the marker: {:?}",
        String::from_utf8_lossy(&seen.lock().unwrap())
    );
    assert!(
        wait_for_screen(&s, "MyTerm-LOG-RED"),
        "screen shows the marker"
    );
    // Wait for the child to exit and the output to settle (no more chunks reach the sink).
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut last_len = 0;
    let mut stable_since = Instant::now();
    loop {
        let len = seen.lock().unwrap().len();
        if len != last_len {
            last_len = len;
            stable_since = Instant::now();
        }
        if s.exit_reason().is_some() && stable_since.elapsed() >= Duration::from_millis(300) {
            break;
        }
        if Instant::now() >= deadline {
            panic!("output did not settle after the child exited");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    // The fixture is coloured: the received stream carries an ESC byte.
    let received = seen.lock().unwrap().clone();
    assert!(
        received.contains(&0x1b),
        "the fixture must carry an ANSI colour sequence: {:?}",
        String::from_utf8_lossy(&received)
    );
    assert!(plain.close(Duration::from_secs(10)), "plain logger flushed");
    assert!(raw.close(Duration::from_secs(10)), "raw logger flushed");

    let raw_bytes = std::fs::read(dir.join("raw-conpty.log")).expect("read raw log");
    assert_eq!(
        raw_bytes, received,
        "raw log must be byte-identical to the received stream"
    );
    let plain_text = std::fs::read_to_string(dir.join("conpty.log")).expect("read plain log");
    assert!(
        !plain_text.contains('\x1b'),
        "plain log must contain no ESC bytes: {plain_text:?}"
    );
    assert!(
        plain_text.contains("MyTerm-LOG-RED"),
        "plain log must contain the text: {plain_text:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// TERM-014 acceptance 5 on Windows: input typed at a no-echo prompt never reaches the output sink (there is no
/// input path to the log).
#[test]
fn conpty_local_session_input_never_reaches_output_sink() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen_sink = seen.clone();
    let cmd = Command {
        program: Some("powershell.exe".into()),
        args: vec![
            "-NoProfile".into(),
            "-Command".into(),
            "Write-Output 'MyTerm-READY'; $s = Read-Host -AsSecureString; Write-Host ('LEN=' + $s.Length)".into(),
        ],
        ..Default::default()
    };
    let s = Session::spawn(&cmd, session_size(80, 24), |_| {}).expect("spawn powershell");
    s.set_output_sink(Some(Box::new(move |b: &[u8]| {
        seen_sink.lock().unwrap().extend_from_slice(b);
    })))
    .expect("install output sink");
    assert!(
        wait_for_bytes(&seen, b"MyTerm-READY"),
        "powershell reached the hidden prompt: {:?}",
        String::from_utf8_lossy(&seen.lock().unwrap())
    );
    std::thread::sleep(Duration::from_millis(200));
    s.write(b"MyTerm-SECRET-42\r");
    assert!(
        wait_for_bytes(&seen, b"LEN=16"),
        "the hidden prompt read the secret: {:?}",
        String::from_utf8_lossy(&seen.lock().unwrap())
    );
    std::thread::sleep(Duration::from_millis(100));
    let text = String::from_utf8_lossy(&seen.lock().unwrap()).to_string();
    assert!(
        !text.contains("MyTerm-SECRET-42"),
        "typed input must never reach the output sink: {text:?}"
    );
}

/// TERM-014 on Windows: the ConPTY backend resizes through `ResizePseudoConsole` and keeps working (input, output,
/// exit code) after the resize.
#[test]
fn conpty_local_session_resize_and_exit() {
    let cmd = Command {
        program: Some("cmd.exe".into()),
        ..Default::default()
    };
    let mut s = Session::spawn(&cmd, session_size(80, 24), |_| {}).expect("spawn cmd");
    s.resize(session_size(100, 30));
    assert_eq!(s.size().cols, 100, "session size updated");
    s.write(b"echo MyTerm-RESIZED-MARKER\r");
    assert!(
        wait_for_screen(&s, "MyTerm-RESIZED-MARKER"),
        "shell still works after the resize"
    );
    s.write(b"exit 9\r");
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut reason = None;
    while Instant::now() < deadline && reason.is_none() {
        reason = s.exit_reason();
        if reason.is_none() {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    assert_eq!(
        reason.as_deref(),
        Some("exit code 9"),
        "child exit code after resize"
    );
}

/// TERM-005 on Windows: a local ConPTY shell with a cold tier configured auto-captures the lines that scroll
/// into history through the session's own `Feeder`, and reads them back byte-identical.
#[test]
fn conpty_session_auto_captures_cold_tier() {
    let cmd = Command {
        program: Some("cmd.exe".into()),
        args: vec![
            "/c".into(),
            "(for /L %i in (1,1,300) do @echo MyTerm-cold-line-%i)".into(),
        ],
        scrollback_max_bytes: Some(1024 * 1024),
        ..Default::default()
    };
    let s = Session::spawn(&cmd, session_size(80, 24), |_| {}).expect("spawn cmd");
    assert!(
        wait_for_screen(&s, "MyTerm-cold-line-300"),
        "the shell printed all 300 lines"
    );
    let deadline = Instant::now() + Duration::from_secs(20);
    let stats = loop {
        let stats = s.cold_tier_stats().expect("cold tier configured");
        if stats.lines >= 200 || Instant::now() >= deadline {
            break stats;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(
        stats.lines >= 200,
        "feed path auto-captured scrolled history into the cold tier: {stats:?}"
    );
    let lines: Vec<String> = (0..stats.lines)
        .map(|i| s.cold_tier_get(i).expect("cold-tier line readable"))
        .collect();
    for i in [1u32, 2, 50, 100, 150, 200, 250] {
        let want = format!("MyTerm-cold-line-{i}");
        assert!(
            lines.iter().any(|l| l == &want),
            "cold-tier line {i} is byte-identical: missing {want:?} in {} lines",
            lines.len()
        );
    }
    // No trailing-blank storage: stored lines carry no trailing spaces.
    assert!(
        lines
            .iter()
            .all(|l| !l.ends_with(' ') && !l.ends_with('\t')),
        "trailing blanks are not stored in the cold tier"
    );
}

/// TERM-006 on Windows: a real ConPTY shell fills the cold tier while streaming; plain and regex search find
/// cold-tier lines (with `cold_tier_line: Some`), and the find bar's total count includes the cold-tier matches
/// on top of the hot-grid ones, without changing the grid.
#[test]
fn conpty_scrollback_search_covers_hot_and_cold_tier() {
    const PLAIN: SearchOptions = SearchOptions {
        case_sensitive: false,
        regex: false,
    };
    const REGEX: SearchOptions = SearchOptions {
        case_sensitive: false,
        regex: true,
    };
    let cmd = Command {
        program: Some("cmd.exe".into()),
        args: vec![
            "/c".into(),
            "(for /L %i in (1,1,300) do @echo MyTerm-search-line-%i)".into(),
        ],
        scrollback_max_bytes: Some(1024 * 1024),
        ..Default::default()
    };
    let s = Session::spawn(&cmd, session_size(80, 24), |_| {}).expect("spawn cmd");
    assert!(
        wait_for_screen(&s, "MyTerm-search-line-300"),
        "the shell printed all 300 lines"
    );
    let deadline = Instant::now() + Duration::from_secs(20);
    let stats = loop {
        let stats = s.cold_tier_stats().expect("cold tier configured");
        if stats.lines >= 200 || Instant::now() >= deadline {
            break stats;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(
        stats.lines >= 200,
        "feed path auto-captured scrolled history into the cold tier: {stats:?}"
    );

    // Plain search for an old line: it is in the cold tier, byte-identical.
    let line = "MyTerm-search-line-50";
    let r = s.search(line, PLAIN).expect("plain search");
    let cold = r
        .matches
        .iter()
        .find(|m| m.cold_tier_line.is_some())
        .expect("cold-tier match for line 50");
    assert_eq!(
        s.match_text(cold),
        line,
        "cold-tier line text is byte-identical"
    );

    // Regex search over cold-tier lines: the 2xx lines match across both tiers, including cold ones.
    let r = s
        .search(r"MyTerm-search-line-2\d\d", REGEX)
        .expect("regex search");
    assert!(
        r.matches.len() >= 100,
        "regex matches across hot and cold tiers: {}",
        r.matches.len()
    );
    assert!(
        r.matches.iter().any(|m| m.cold_tier_line.is_some()),
        "regex search found cold-tier matches"
    );

    // find counts hot and cold matches together: strictly more than the hot-grid matches alone, and its total
    // matches search's count for the same query.
    let grid = |s: &Session| {
        let snap = s.snapshot(&Palette::default());
        (s.size(), snap.cols, snap.rows)
    };
    let before = grid(&s);
    let all = s.search("MyTerm-search-line-", PLAIN).expect("search");
    let hot_only = all
        .matches
        .iter()
        .filter(|m| m.cold_tier_line.is_none())
        .count();
    let cold_only = all
        .matches
        .iter()
        .filter(|m| m.cold_tier_line.is_some())
        .count();
    assert!(hot_only > 0 && cold_only > 0, "matches in both tiers");
    let st = s.find("MyTerm-search-line-", PLAIN).expect("find");
    assert_eq!(st.total, all.matches.len(), "find total counts hot + cold");
    assert_eq!(st.total, hot_only + cold_only);
    assert!(
        st.total > hot_only,
        "find total includes the cold-tier matches: {} vs {hot_only} hot",
        st.total
    );
    let st = s.find_step(true).expect("active find");
    assert_eq!(st.total, all.matches.len(), "total unchanged by a step");
    assert_eq!(grid(&s), before, "find and stepping never resize the grid");
    s.find_clear();
    assert_eq!(grid(&s), before);
}

/// TERM-005 acceptance 2 on Windows (scaled): a real ConPTY flood keeps the compressed cold tier within its byte
/// cap, evicting the oldest lines and keeping the newest.
#[test]
fn conpty_session_cold_tier_cap_holds_under_flood() {
    let cap = 2048;
    let cmd = Command {
        program: Some("cmd.exe".into()),
        args: vec![
            "/c".into(),
            "(for /L %i in (1,1,8000) do @echo MyTerm-flood-line-%i filler filler filler)".into(),
        ],
        scrollback_max_bytes: Some(cap),
        ..Default::default()
    };
    let s = Session::spawn(&cmd, session_size(80, 24), |_| {}).expect("spawn cmd");
    assert!(
        wait_for_screen(&s, "MyTerm-flood-line-8000"),
        "the shell printed all 8000 lines"
    );
    let deadline = Instant::now() + Duration::from_secs(20);
    let stats = loop {
        let stats = s.cold_tier_stats().expect("cold tier configured");
        if stats.lines > 0 || Instant::now() >= deadline {
            break stats;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(stats.lines > 0, "flood captured lines: {stats:?}");
    assert!(
        stats.bytes <= cap,
        "byte cap holds under ConPTY flood: {stats:?} > {cap}"
    );
    let lines: Vec<String> = (0..stats.lines)
        .map(|i| s.cold_tier_get(i).expect("cold-tier line readable"))
        .collect();
    assert!(
        !lines
            .iter()
            .any(|l| l == "MyTerm-flood-line-1 filler filler filler"),
        "the oldest flood line was evicted"
    );
    assert!(
        lines
            .iter()
            .any(|l| l == "MyTerm-flood-line-7900 filler filler filler"),
        "the newest flood lines survive in {} lines",
        lines.len()
    );
}
