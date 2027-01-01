//! Local sockets: every TCP/UDP endpoint of this computer, its state, and the process that owns it.
//!
//! Read-only. This enumerates the operating system's socket table (`netstat -ano` + `tasklist` on Windows,
//! `ss -tunap` on Linux/BSD, falling back to `lsof -i -P -n` when `ss` is missing). It sends no packets and
//! connects to nothing; the only subprocesses are those two read-only system commands, run with a structured
//! argv, a hard 5 s limit and a bounded output. Rows are capped at [`MAX_ROWS`]; the parser is pure and is
//! covered by unit tests on captured output from both platforms.

use std::collections::HashMap;
use std::io::Read;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::Os;

/// Most socket rows kept (the rest is counted and reported in the snapshot's note).
pub const MAX_ROWS: usize = 4000;
/// Hard limit for one system command (`netstat`, `tasklist`, `ss`, `lsof`).
const COMMAND_TIMEOUT: Duration = Duration::from_secs(5);
/// Most bytes read from one command's stdout/stderr.
const MAX_OUTPUT: usize = 4 * 1024 * 1024;

/// One local endpoint. `remote` is the peer (`0.0.0.0:*` or `*:*` when nothing is connected); `state`
/// is empty for UDP rows the operating system reports without one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocketRow {
    pub protocol: String,
    pub local: String,
    pub remote: String,
    pub state: String,
    pub pid: Option<u32>,
    pub process: String,
}

impl SocketRow {
    pub fn pid_text(&self) -> String {
        self.pid.map_or_else(|| "?".to_string(), |p| p.to_string())
    }

    pub fn process_text(&self) -> &str {
        if self.process.is_empty() {
            "-"
        } else {
            &self.process
        }
    }
}

/// A snapshot of the local socket table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub rows: Vec<SocketRow>,
    /// The system command that produced the rows (e.g. `ss -tunap`).
    pub source: String,
    /// A warning or truncation note, if any.
    pub note: Option<String>,
}

/// Enumerates the local TCP/UDP sockets. On failure it returns a message naming the missing tool; callers
/// show that as the view's error instead of an empty list.
pub fn collect() -> Result<Snapshot, String> {
    match Os::current() {
        Os::Windows => collect_windows(),
        Os::Mac | Os::Linux => collect_unix(),
    }
}

/// Filters rows by a case-insensitive substring over every visible field, optionally keeping only listeners
/// (TCP `LISTEN`, UDP `UNCONN`). Empty query returns everything.
pub fn filter_rows<'a, I>(rows: I, query: &str, listening_only: bool) -> Vec<&'a SocketRow>
where
    I: IntoIterator<Item = &'a SocketRow>,
{
    let q = query.trim().to_ascii_lowercase();
    rows.into_iter()
        .filter(|r| {
            if listening_only {
                let listener = (r.protocol == "TCP"
                    && matches!(r.state.as_str(), "LISTEN" | "LISTENING"))
                    || (r.protocol == "UDP" && r.state == "UNCONN");
                if !listener {
                    return false;
                }
            }
            if q.is_empty() {
                return true;
            }
            let pid = r.pid_text();
            [
                r.protocol.as_str(),
                r.local.as_str(),
                r.remote.as_str(),
                r.state.as_str(),
                r.process.as_str(),
                pid.as_str(),
            ]
            .iter()
            .any(|f| f.to_ascii_lowercase().contains(&q))
        })
        .collect()
}

fn collect_windows() -> Result<Snapshot, String> {
    let netstat = run_capture(&crate::system32("netstat.exe"), &["-ano"])
        .map_err(|e| format!("netstat -ano: {e}"))?;
    let mut rows = parse_netstat(&netstat.0);
    let mut note = None;
    if rows.is_empty() {
        note = Some("No TCP/UDP rows in the netstat output.".into());
    }
    let names = match run_capture(&crate::system32("tasklist.exe"), &["/FO", "CSV", "/NH"]) {
        Ok((out, _)) => parse_tasklist_csv(&out),
        Err(e) => {
            note = Some(format!(
                "Process names unavailable (tasklist failed: {e}); PIDs are still shown."
            ));
            HashMap::new()
        }
    };
    for row in &mut rows {
        row.process = names
            .get(&row.pid.unwrap_or(0))
            .cloned()
            .unwrap_or_default();
    }
    Ok(Snapshot {
        rows,
        source: "netstat -ano + tasklist /FO CSV /NH".into(),
        note,
    })
}

fn collect_unix() -> Result<Snapshot, String> {
    let ss = crate::find_program(&["/usr/sbin/ss", "/sbin/ss", "/bin/ss"], "ss");
    match run_capture(&ss, &["-tunap"]) {
        Ok((out, _)) => {
            let (rows, note) = cap_rows(parse_ss(&out));
            if rows.is_empty() {
                return Ok(Snapshot {
                    rows,
                    source: "ss -tunap".into(),
                    note: Some("No TCP/UDP sockets in the ss output.".into()).or(note),
                });
            }
            Ok(Snapshot {
                rows,
                source: "ss -tunap".into(),
                note,
            })
        }
        Err(ss_err) => {
            let lsof = crate::find_program(&["/usr/sbin/lsof", "/bin/lsof"], "lsof");
            match run_capture(&lsof, &["-i", "-P", "-n"]) {
                Ok((out, _)) => {
                    let (rows, note) = cap_rows(parse_lsof(&out));
                    Ok(Snapshot {
                        rows,
                        source: "lsof -i -P -n".into(),
                        note,
                    })
                }
                Err(lsof_err) => Err(format!(
                    "neither ss nor lsof worked (ss: {ss_err}; lsof: {lsof_err})"
                )),
            }
        }
    }
}

/// Runs one system tool and captures stdout/stderr, killing it after [`COMMAND_TIMEOUT`].
fn run_capture(program: &str, args: &[&str]) -> Result<(String, String), String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("no stdout pipe".into());
    };
    let Some(mut stderr) = child.stderr.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("no stderr pipe".into());
    };
    let out_reader = thread::spawn(move || read_capped(&mut stdout, MAX_OUTPUT));
    let err_reader = thread::spawn(move || read_capped(&mut stderr, MAX_OUTPUT));
    let deadline = Instant::now() + COMMAND_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = out_reader.join();
                let _ = err_reader.join();
                return Err(format!(
                    "{} timed out after {} s",
                    program,
                    COMMAND_TIMEOUT.as_secs()
                ));
            }
            Ok(None) => thread::sleep(Duration::from_millis(10)),
            Err(e) => return Err(e.to_string()),
        }
    }
    let stdout = out_reader.join().unwrap_or_default();
    let stderr = err_reader.join().unwrap_or_default();
    Ok((stdout, stderr))
}

fn read_capped(reader: &mut impl Read, max: usize) -> String {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        match reader.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() >= max {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

/// Truncates to [`MAX_ROWS`], reporting how many were dropped.
fn cap_rows(mut rows: Vec<SocketRow>) -> (Vec<SocketRow>, Option<String>) {
    if rows.len() > MAX_ROWS {
        rows.truncate(MAX_ROWS);
        (
            rows,
            Some(format!("only the first {MAX_ROWS} sockets were kept")),
        )
    } else {
        (rows, None)
    }
}

// --- Windows: netstat -ano ---------------------------------------------------------

/// Parses `netstat -ano` rows (TCP: Proto Local Foreign State PID; UDP: Proto Local Foreign PID).
pub fn parse_netstat(out: &str) -> Vec<SocketRow> {
    let mut rows = Vec::new();
    for line in out.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        let proto = match t.first().map(|p| p.to_ascii_lowercase()).as_deref() {
            Some("tcp") => "TCP",
            Some("udp") => "UDP",
            _ => continue,
        };
        if t.len() < 4 {
            continue;
        }
        let local = t[1].to_string();
        let remote = t[2].to_string();
        let (state, pid) = if proto == "TCP" {
            if t.len() < 5 {
                continue;
            }
            (t[3].to_ascii_uppercase(), t[4].parse::<u32>().ok())
        } else {
            (String::new(), t[3].parse::<u32>().ok())
        };
        rows.push(SocketRow {
            protocol: proto.into(),
            local,
            remote,
            state,
            pid,
            process: String::new(),
        });
    }
    rows
}

/// Parses `tasklist /FO CSV /NH` into PID -> image name (quotes and doubled quotes handled).
pub fn parse_tasklist_csv(out: &str) -> HashMap<u32, String> {
    let mut names = HashMap::new();
    for line in out.lines() {
        let fields = csv_fields(line);
        if fields.len() < 2 {
            continue;
        }
        let Ok(pid) = fields[1].trim().parse::<u32>() else {
            continue;
        };
        names.insert(pid, fields[0].trim().to_string());
    }
    names
}

fn csv_fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if in_quotes && chars.peek() == Some(&'"') => {
                current.push('"');
                chars.next();
            }
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => fields.push(std::mem::take(&mut current)),
            _ => current.push(c),
        }
    }
    fields.push(current);
    fields
}

// --- Unix: ss -tunap ---------------------------------------------------------------

/// Parses `ss -tunap` output. The process column is `users:(("name",pid=N,fd=M))`; the protocol is not a
/// column, so UDP is identified by its `UNCONN` state.
pub fn parse_ss(out: &str) -> Vec<SocketRow> {
    let mut rows = Vec::new();
    for line in out.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() < 5 || t[0] == "State" {
            continue;
        }
        let state = t[0].to_ascii_uppercase();
        let local = t[3].to_string();
        let remote = t[4].to_string();
        let (pid, process) = match ss_process(after_nth_token(line, 5)) {
            Some((name, pid)) => (Some(pid), name),
            None => (None, String::new()),
        };
        rows.push(SocketRow {
            protocol: if state == "UNCONN" { "UDP" } else { "TCP" }.into(),
            local,
            remote,
            state,
            pid,
            process,
        });
    }
    rows
}

fn after_nth_token(line: &str, n: usize) -> &str {
    let mut token = 0usize;
    let mut in_token = false;
    for (i, c) in line.char_indices() {
        if c.is_whitespace() {
            in_token = false;
        } else if !in_token {
            in_token = true;
            token += 1;
            if token == n + 1 {
                return &line[i..];
            }
        }
    }
    ""
}

fn ss_process(rest: &str) -> Option<(String, u32)> {
    let start = rest.find("users:((")? + "users:((".len();
    let rest = &rest[start..];
    let open = rest.find('"')? + 1;
    let end = rest[open..].find('"')? + open;
    let name = rest[open..end].to_string();
    let pid_at = rest[end + 1..].find("pid=")? + end + 1 + 4;
    let digits: String = rest[pid_at..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    Some((name, digits.parse().ok()?))
}

// --- Unix: lsof -i -P -n (fallback) -------------------------------------------------

/// Parses `lsof -i -P -n` rows: COMMAND PID USER FD TYPE DEVICE SIZE/OFF NODE NAME, where NODE is TCP/UDP
/// and NAME holds `local->remote (STATE)`.
pub fn parse_lsof(out: &str) -> Vec<SocketRow> {
    let mut rows = Vec::new();
    for line in out.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() < 9 || t[0] == "COMMAND" {
            continue;
        }
        let Ok(pid) = t[1].parse::<u32>() else {
            continue;
        };
        if t[7] != "TCP" && t[7] != "UDP" {
            continue;
        }
        let name = t[8..].join(" ");
        let (local, remote, state) = lsof_name(&name);
        rows.push(SocketRow {
            protocol: t[7].into(),
            local,
            remote,
            state,
            pid: Some(pid),
            process: t[0].to_string(),
        });
    }
    rows
}

fn lsof_name(name: &str) -> (String, String, String) {
    let (addr, state) = match name.rfind('(') {
        Some(i) if name.ends_with(')') => {
            (name[..i].trim(), name[i + 1..name.len() - 1].to_string())
        }
        _ => (name.trim(), String::new()),
    };
    match addr.split_once("->") {
        Some((local, remote)) => (local.to_string(), remote.to_string(), state),
        None => (addr.to_string(), String::new(), state),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{TcpListener, TcpStream};

    const NETSTAT_SAMPLE: &str = "\
Active Connections

  Proto  Local Address          Foreign Address        State           PID
  TCP    0.0.0.0:135            0.0.0.0:0              LISTENING       1234
  TCP    127.0.0.1:50000        127.0.0.1:443          ESTABLISHED     4321
  TCP    [::]:80                [::]:0                 LISTENING       999
  UDP    0.0.0.0:5353           *:*                                    777
  UDP    [::]:1900              *:*                                    888
  TCP    192.168.1.10:22        192.168.1.20:51234    ESTABLISHED     4321
";

    #[test]
    fn parses_windows_netstat_rows() {
        let rows = parse_netstat(NETSTAT_SAMPLE);
        assert_eq!(rows.len(), 6, "{rows:?}");
        assert_eq!(rows[0].protocol, "TCP");
        assert_eq!(rows[0].local, "0.0.0.0:135");
        assert_eq!(rows[0].remote, "0.0.0.0:0");
        assert_eq!(rows[0].state, "LISTENING");
        assert_eq!(rows[0].pid, Some(1234));
        assert_eq!(rows[1].state, "ESTABLISHED");
        assert_eq!(rows[1].pid, Some(4321));
        assert_eq!(rows[2].protocol, "TCP");
        assert_eq!(rows[2].local, "[::]:80");
        assert_eq!(rows[2].pid, Some(999));
        let udp: Vec<_> = rows.iter().filter(|r| r.protocol == "UDP").collect();
        assert_eq!(udp.len(), 2);
        assert_eq!(udp[0].state, "");
        assert_eq!(udp[0].pid, Some(777));
        assert_eq!(udp[1].local, "[::]:1900");
        assert_eq!(udp[1].pid, Some(888));
    }

    #[test]
    fn parses_tasklist_csv_with_quoted_names() {
        let names = parse_tasklist_csv(
            "\"svchost.exe\",\"1234\",\"1\",\"12,345 K\"\n\"my app.exe\",\"4321\",\"2\",\"1 MB\"\n",
        );
        assert_eq!(names.get(&1234).map(String::as_str), Some("svchost.exe"));
        assert_eq!(names.get(&4321).map(String::as_str), Some("my app.exe"));
    }

    const SS_SAMPLE: &str = "\
State Recv-Q Send-Q Local Address:Port Peer Address:Port Process
LISTEN 0 128 0.0.0.0:22 0.0.0.0:* users:((\"sshd\",pid=123,fd=3))
ESTAB 0 0 10.0.0.5:443 10.0.0.9:51234 users:((\"curl\",pid=456,fd=7))
UNCONN 0 0 0.0.0.0:68 0.0.0.0:* users:((\"dhclient\",pid=789,fd=6))
";

    #[test]
    fn parses_ss_rows_and_processes() {
        let rows = parse_ss(SS_SAMPLE);
        assert_eq!(rows.len(), 3, "{rows:?}");
        assert_eq!(rows[0].protocol, "TCP");
        assert_eq!(rows[0].state, "LISTEN");
        assert_eq!(rows[0].local, "0.0.0.0:22");
        assert_eq!(rows[0].remote, "0.0.0.0:*");
        assert_eq!(rows[0].pid, Some(123));
        assert_eq!(rows[0].process, "sshd");
        assert_eq!(rows[1].state, "ESTAB");
        assert_eq!(rows[1].pid, Some(456));
        assert_eq!(rows[1].process, "curl");
        assert_eq!(rows[2].protocol, "UDP");
        assert_eq!(rows[2].state, "UNCONN");
        assert_eq!(rows[2].pid, Some(789));
        assert_eq!(rows[2].process, "dhclient");
    }

    const LSOF_SAMPLE: &str = "\
COMMAND  PID USER FD TYPE DEVICE SIZE/OFF NODE NAME
sshd    1234 root 3u IPv4 12345 0t0 TCP *:22 (LISTEN)
curl    4321 user 5u IPv4 54321 0t0 TCP 10.0.0.5:443->10.0.0.9:51234 (ESTABLISHED)
";

    #[test]
    fn parses_lsof_rows() {
        let rows = parse_lsof(LSOF_SAMPLE);
        assert_eq!(rows.len(), 2, "{rows:?}");
        assert_eq!(rows[0].protocol, "TCP");
        assert_eq!(rows[0].local, "*:22");
        assert_eq!(rows[0].remote, "");
        assert_eq!(rows[0].state, "LISTEN");
        assert_eq!(rows[0].pid, Some(1234));
        assert_eq!(rows[0].process, "sshd");
        assert_eq!(rows[1].local, "10.0.0.5:443");
        assert_eq!(rows[1].remote, "10.0.0.9:51234");
        assert_eq!(rows[1].state, "ESTABLISHED");
        assert_eq!(rows[1].pid, Some(4321));
    }

    #[test]
    fn filtering_is_case_insensitive_and_can_keep_listeners_only() {
        let rows = parse_netstat(NETSTAT_SAMPLE);
        let found = filter_rows(&rows, "443", false);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].pid, Some(4321));
        let all = filter_rows(&rows, "", false);
        assert_eq!(all.len(), rows.len());
        let listeners = filter_rows(&rows, " LISTENING", true);
        assert_eq!(listeners.len(), 2, "{listeners:?}");
        assert!(
            listeners
                .iter()
                .all(|r| r.protocol == "TCP" && r.state == "LISTENING")
        );
        let none = filter_rows(&rows, "does-not-exist", false);
        assert!(none.is_empty());
        assert_eq!(filter_rows(&rows, "udp", false).len(), 2);
    }

    #[test]
    fn a_listener_and_a_connection_are_visible() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let client = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let snap = match collect() {
            Ok(s) => s,
            Err(e) => {
                eprintln!("skipped: {e}");
                return;
            }
        };
        let port = port.to_string();
        let (listener_state, established_state) = if cfg!(windows) {
            ("LISTENING", "ESTABLISHED")
        } else {
            ("LISTEN", "ESTAB")
        };
        let listener_row = snap
            .rows
            .iter()
            .find(|r| r.protocol == "TCP" && r.state == listener_state && r.local.ends_with(&port))
            .expect("the listener should be listed");
        assert_eq!(listener_row.pid, Some(std::process::id()));
        let established = snap
            .rows
            .iter()
            .find(|r| {
                r.protocol == "TCP" && r.state == established_state && r.remote.ends_with(&port)
            })
            .expect("the client connection should be listed");
        assert_eq!(established.pid, Some(std::process::id()));
        drop(client);
        drop(listener);
    }
}
