//! Ping through the system `ping` (macOS/Linux/Windows), parsed line by line.
//!
//! The system tool is used because ICMP needs privileges an app should not hold. It is started with structured
//! arguments (never a shell) and, on macOS and Linux, under the C locale, so its output is English. Windows `ping` is
//! localized by the display language and writes in the console code page; the Windows parser therefore keys on
//! the parts that never change (`TTL=`, `=`/`<` before a number, the blank line before the statistics) rather than
//! on words, and the summary is computed from the replies MyTerm saw, not from translated text.

use crate::Os;
use crate::validate::Target;

/// Most echo requests per run.
pub const MAX_COUNT: u32 = 100;
/// Longest wait for one reply.
pub const MAX_WAIT_MS: u32 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PingOptions {
    /// Echo requests to send (1–100).
    pub count: u32,
    /// How long to wait for each reply, in milliseconds (500–10000).
    pub wait_ms: u32,
}

impl Default for PingOptions {
    fn default() -> Self {
        PingOptions {
            count: 4,
            wait_ms: 2000,
        }
    }
}

impl PingOptions {
    pub fn clamped(self) -> PingOptions {
        PingOptions {
            count: self.count.clamp(1, MAX_COUNT),
            wait_ms: self.wait_ms.clamp(500, MAX_WAIT_MS),
        }
    }

    /// Hard limit for the whole run: one second between requests plus the last reply's wait, plus slack.
    pub fn time_limit(self) -> std::time::Duration {
        let o = self.clamped();
        std::time::Duration::from_millis(u64::from(o.count) * 1000 + u64::from(o.wait_ms) + 5000)
    }
}

/// A program and its argv, built from validated values only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    pub program: String,
    pub args: Vec<String>,
    /// Run under `LC_ALL=C` so the output is the format the parser expects (macOS, Linux).
    pub c_locale: bool,
}

/// The `ping` command line for `os`.
pub fn command(os: Os, target: &Target, opts: PingOptions) -> Invocation {
    let o = opts.clamped();
    let count = o.count.to_string();
    let t = target.as_str().to_string();
    match os {
        // macOS: `-W` is milliseconds. IPv6 needs `ping6`, which has no per-reply wait (the run's limit covers it).
        Os::Mac if target.is_ipv6() => Invocation {
            program: crate::find_program(&["/sbin/ping6"], "ping6"),
            args: vec!["-n".into(), "-c".into(), count, "--".into(), t],
            c_locale: true,
        },
        Os::Mac => Invocation {
            program: crate::find_program(&["/sbin/ping"], "ping"),
            args: vec![
                "-n".into(),
                "-c".into(),
                count,
                "-W".into(),
                o.wait_ms.to_string(),
                "--".into(),
                t,
            ],
            c_locale: true,
        },
        // Linux (iputils, BusyBox): `-W` is whole seconds; `ping` handles IPv6 itself.
        Os::Linux => Invocation {
            program: crate::find_program(
                &["/usr/bin/ping", "/bin/ping", "/usr/sbin/ping", "/sbin/ping"],
                "ping",
            ),
            args: vec![
                "-n".into(),
                "-c".into(),
                count,
                "-W".into(),
                o.wait_ms.div_ceil(1000).to_string(),
                "--".into(),
                t,
            ],
            c_locale: true,
        },
        // Windows: `-n` count, `-w` milliseconds. Its parser takes no `--`; the target never starts with `-`.
        Os::Windows => Invocation {
            program: crate::system32("PING.EXE"),
            args: vec!["-n".into(), count, "-w".into(), o.wait_ms.to_string(), t],
            c_locale: false,
        },
    }
}

/// One echo reply.
#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    /// Sequence number as MyTerm counts it (1-based on every OS).
    pub seq: u32,
    pub rtt_ms: f64,
    /// Windows prints `time<1ms`: the true time is below `rtt_ms`.
    pub below: bool,
    pub ttl: Option<u8>,
}

/// A result for one echo request.
#[derive(Debug, Clone, PartialEq)]
pub enum PingEvent {
    Reply(Reply),
    /// No reply. `reason` is set when the network said why (e.g. "Destination Host Unreachable").
    Lost {
        seq: u32,
        reason: Option<String>,
    },
}

/// What a single output line means.
#[derive(Debug, Clone, PartialEq)]
pub enum Line {
    /// `seq` is 1-based on every OS (macOS and BusyBox count from 0; the parser shifts them).
    Reply {
        seq: u32,
        rtt_ms: f64,
        below: bool,
        ttl: Option<u8>,
    },
    Lost {
        seq: Option<u32>,
        reason: Option<String>,
    },
    /// The tool's own count of requests sent (Unix statistics line, Windows "Packets" line).
    Sent(u32),
    Other,
}

/// Statistics MyTerm computes from what it saw.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PingSummary {
    pub sent: u32,
    pub received: u32,
    pub min_ms: Option<f64>,
    pub avg_ms: Option<f64>,
    pub max_ms: Option<f64>,
}

impl PingSummary {
    pub fn loss_pct(&self) -> f64 {
        if self.sent == 0 {
            0.0
        } else {
            f64::from(self.sent - self.received.min(self.sent)) * 100.0 / f64::from(self.sent)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WinPhase {
    Header,
    Replies,
    Stats,
    Done,
}

/// Line parser for one OS's `ping` output.
#[derive(Debug, Clone)]
pub struct Parser {
    os: Os,
    phase: WinPhase,
    win_seq: u32,
}

/// The decimal number at the start of `s` (digits and one dot).
fn number_prefix(s: &str) -> Option<&str> {
    let end = s
        .char_indices()
        .find(|&(i, ch)| !(ch.is_ascii_digit() || (ch == '.' && i > 0)))
        .map_or(s.len(), |(i, _)| i);
    let n = s[..end].trim_end_matches('.');
    (!n.is_empty()).then_some(n)
}

/// The number right after `key` (e.g. `ttl=` → `64`).
fn after<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let i = line.find(key)?;
    number_prefix(&line[i + key.len()..])
}

/// Every `=N` / `<N` / `= N` number in a line, with the byte offset of the `=`/`<` (Windows).
fn win_numbers(line: &str) -> Vec<(usize, f64, bool)> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    for (i, &ch) in b.iter().enumerate() {
        if ch == b'=' || ch == b'<' {
            let rest = line[i + 1..].trim_start();
            if let Some(n) = number_prefix(rest)
                && let Ok(v) = n.parse::<f64>()
            {
                out.push((i, v, ch == b'<'));
            }
        }
    }
    out
}

impl Parser {
    pub fn new(os: Os) -> Parser {
        Parser {
            os,
            phase: WinPhase::Header,
            win_seq: 0,
        }
    }

    pub fn line(&mut self, raw: &str) -> Line {
        let line = raw.trim();
        match self.os {
            Os::Windows => self.windows(line),
            Os::Mac | Os::Linux => self.unix(line),
        }
    }

    fn windows(&mut self, line: &str) -> Line {
        match self.phase {
            WinPhase::Header => {
                if !line.is_empty() {
                    self.phase = WinPhase::Replies;
                }
                Line::Other
            }
            WinPhase::Replies if line.is_empty() => {
                self.phase = WinPhase::Stats;
                Line::Other
            }
            WinPhase::Replies => {
                self.win_seq += 1;
                let seq = self.win_seq;
                let nums = win_numbers(line);
                let upper = line.to_ascii_uppercase();
                let ttl_at = upper.find("TTL=");
                // The time is the last `=N`/`<N` before `TTL=` (IPv4), or the only one on the line (IPv6 has no TTL).
                let time = nums
                    .iter()
                    .rev()
                    .find(|(i, _, _)| ttl_at.is_none_or(|t| *i < t));
                match time {
                    Some(&(_, rtt_ms, below)) if ttl_at.is_some() || nums.len() == 1 => {
                        Line::Reply {
                            seq,
                            rtt_ms,
                            below,
                            ttl: ttl_at.and_then(|t| after(&upper[t..], "TTL=")?.parse().ok()),
                        }
                    }
                    // "Request timed out." / "Destination host unreachable." in the display language. Text that
                    // didn't decode (a non-UTF-8 console code page) is not shown.
                    _ => Line::Lost {
                        seq: Some(seq),
                        reason: (!line.contains('\u{fffd}')).then(|| line.to_string()),
                    },
                }
            }
            WinPhase::Stats => {
                // "Packets: Sent = 4, Received = 3, Lost = 1" in any language: the first line with three numbers.
                let nums = win_numbers(line);
                if nums.len() >= 3 {
                    self.phase = WinPhase::Done;
                    return Line::Sent(nums[0].1 as u32);
                }
                Line::Other
            }
            WinPhase::Done => Line::Other,
        }
    }

    /// macOS `ping`/`ping6`, Linux iputils and BusyBox, all under `LC_ALL=C`.
    fn unix(&self, line: &str) -> Line {
        // macOS counts from 0 (`icmp_seq=0`), iputils from 1, BusyBox (`seq=`) from 0.
        let zero_based_icmp = self.os == Os::Mac;
        let seq_of = |line: &str| -> Option<u32> {
            if let Some(s) = after(line, "icmp_seq=").and_then(|s| s.parse::<u32>().ok()) {
                Some(s + u32::from(zero_based_icmp))
            } else {
                after(line, "seq=")
                    .and_then(|s| s.parse::<u32>().ok())
                    .map(|s| s + 1)
            }
        };
        if line.contains(" bytes from ") && (line.contains("time=") || line.contains("time<")) {
            let (rtt, below) = match after(line, "time=") {
                Some(t) => (t, false),
                None => (after(line, "time<").unwrap_or(""), true),
            };
            let ttl = after(line, "ttl=").or_else(|| after(line, "hlim="));
            return match (seq_of(line), rtt.parse::<f64>()) {
                (Some(seq), Ok(rtt_ms)) => Line::Reply {
                    seq,
                    rtt_ms,
                    below,
                    ttl: ttl.and_then(|t| t.parse().ok()),
                },
                _ => Line::Other,
            };
        }
        if let Some(rest) = line.strip_prefix("Request timeout for icmp_seq") {
            return Line::Lost {
                seq: number_prefix(rest.trim_start())
                    .and_then(|s| s.parse::<u32>().ok())
                    .map(|s| s + 1),
                reason: None,
            };
        }
        let lower = line.to_ascii_lowercase();
        if lower.contains("unreachable")
            || lower.contains("time exceeded")
            || lower.contains("time to live exceeded")
        {
            // Linux: "From 192.0.2.254 icmp_seq=1 Destination Host Unreachable".
            // macOS: "92 bytes from 192.0.2.254: Destination Host Unreachable".
            let reason = if let Some(i) = line.find("icmp_seq=") {
                line[i + "icmp_seq=".len()..]
                    .trim_start_matches(|c: char| c.is_ascii_digit())
                    .trim()
            } else if let Some((_, r)) = line.split_once(": ") {
                r.trim()
            } else {
                line
            };
            return Line::Lost {
                seq: seq_of(line),
                reason: Some(reason.to_string()),
            };
        }
        if line.contains("packets transmitted") {
            return number_prefix(line)
                .and_then(|n| n.parse().ok())
                .map_or(Line::Other, Line::Sent);
        }
        Line::Other
    }
}

/// Turns parsed lines into one result per echo request: fills gaps (Linux prints nothing for a lost reply), drops
/// duplicates, renumbers from 1, and computes the summary.
#[derive(Debug, Clone)]
pub struct Tally {
    count: u32,
    /// Next sequence (MyTerm numbering, 1-based) not yet reported.
    next: u32,
    seen: Vec<bool>,
    rtts: Vec<f64>,
    tool_sent: Option<u32>,
}

impl Tally {
    pub fn new(count: u32) -> Tally {
        let count = count.clamp(1, MAX_COUNT);
        Tally {
            count,
            next: 1,
            seen: vec![false; count as usize + 1],
            rtts: Vec::with_capacity(count as usize),
            tool_sent: None,
        }
    }

    fn lost_until(&mut self, upto: u32, out: &mut Vec<PingEvent>) {
        while self.next < upto && self.next <= self.count {
            let s = self.next;
            if !self.seen[s as usize] {
                self.seen[s as usize] = true;
                out.push(PingEvent::Lost {
                    seq: s,
                    reason: None,
                });
            }
            self.next += 1;
        }
    }

    /// Feeds one parsed line; returns the events it settles (bounded by `count`).
    pub fn feed(&mut self, line: Line) -> Vec<PingEvent> {
        let mut out = Vec::new();
        match line {
            Line::Reply {
                seq,
                rtt_ms,
                below,
                ttl,
            } => {
                let s = seq;
                if s == 0 || s > self.count || self.seen[s as usize] {
                    return out; // out of range, duplicate (DUP!) or already reported lost
                }
                self.lost_until(s, &mut out);
                self.seen[s as usize] = true;
                self.next = self.next.max(s + 1);
                self.rtts.push(rtt_ms);
                out.push(PingEvent::Reply(Reply {
                    seq: s,
                    rtt_ms,
                    below,
                    ttl,
                }));
            }
            Line::Lost { seq, reason } => {
                let s = seq.unwrap_or(self.next);
                if s == 0 || s > self.count || self.seen[s as usize] {
                    return out;
                }
                self.lost_until(s, &mut out);
                self.seen[s as usize] = true;
                self.next = self.next.max(s + 1);
                out.push(PingEvent::Lost { seq: s, reason });
            }
            Line::Sent(n) => self.tool_sent = Some(n.min(self.count)),
            Line::Other => {}
        }
        out
    }

    /// Ends the run. `complete` = the tool exited by itself, so every request it sent and never answered is lost.
    pub fn finish(&mut self, complete: bool) -> (Vec<PingEvent>, PingSummary) {
        let mut out = Vec::new();
        let sent = match (self.tool_sent, complete) {
            (Some(n), _) => n,
            (None, true) => self.count,
            (None, false) => self.next - 1,
        };
        if complete || self.tool_sent.is_some() {
            self.lost_until(sent + 1, &mut out);
        }
        let sent = sent.max(self.next - 1);
        let received = self.rtts.len() as u32;
        let summary = PingSummary {
            sent,
            received,
            min_ms: self.rtts.iter().copied().reduce(f64::min),
            max_ms: self.rtts.iter().copied().reduce(f64::max),
            avg_ms: (!self.rtts.is_empty())
                .then(|| self.rtts.iter().sum::<f64>() / self.rtts.len() as f64),
        };
        (out, summary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(os: Os, count: u32, text: &str, complete: bool) -> (Vec<PingEvent>, PingSummary) {
        let mut p = Parser::new(os);
        let mut t = Tally::new(count);
        let mut ev = Vec::new();
        for l in text.lines() {
            ev.extend(t.feed(p.line(l)));
        }
        let (rest, sum) = t.finish(complete);
        ev.extend(rest);
        (ev, sum)
    }

    fn reply(seq: u32, rtt_ms: f64, ttl: Option<u8>) -> PingEvent {
        PingEvent::Reply(Reply {
            seq,
            rtt_ms,
            below: false,
            ttl,
        })
    }

    fn lost(seq: u32) -> PingEvent {
        PingEvent::Lost { seq, reason: None }
    }

    const MAC: &str = "PING 192.0.2.1 (192.0.2.1): 56 data bytes
64 bytes from 192.0.2.1: icmp_seq=0 ttl=64 time=0.080 ms
Request timeout for icmp_seq 1
64 bytes from 192.0.2.1: icmp_seq=2 ttl=64 time=12.5 ms

--- 192.0.2.1 ping statistics ---
3 packets transmitted, 2 packets received, 33.3% packet loss
round-trip min/avg/max/stddev = 0.080/6.290/12.500/6.210 ms
";

    #[test]
    fn macos() {
        let (ev, s) = run(Os::Mac, 3, MAC, true);
        assert_eq!(
            ev,
            [reply(1, 0.080, Some(64)), lost(2), reply(3, 12.5, Some(64))]
        );
        assert_eq!((s.sent, s.received), (3, 2));
        assert!((s.loss_pct() - 33.333).abs() < 0.01);
        assert_eq!((s.min_ms, s.max_ms), (Some(0.080), Some(12.5)));
    }

    #[test]
    fn macos_ping6_and_unreachable() {
        let text = "PING6(56=40+8+8 bytes) 2001:db8::2 --> 2001:db8::1
16 bytes from 2001:db8::1, icmp_seq=0 hlim=64 time=0.086 ms
92 bytes from 192.0.2.254: Destination Host Unreachable
Vr HL TOS  Len   ID Flg  off TTL Pro  cks      Src      Dst
 4  5  00 5400 1234   0 0000  40  01 1234 192.0.2.2  192.0.2.1

--- 2001:db8::1 ping6 statistics ---
2 packets transmitted, 1 packets received, 50.0% packet loss
";
        let (ev, s) = run(Os::Mac, 2, text, true);
        assert_eq!(
            ev,
            [
                reply(1, 0.086, Some(64)),
                PingEvent::Lost {
                    seq: 2,
                    reason: Some("Destination Host Unreachable".into())
                }
            ]
        );
        assert_eq!((s.sent, s.received), (2, 1));
    }

    #[test]
    fn linux_iputils_no_timeout_lines() {
        // iputils prints nothing for a lost reply; the gap and the statistics line reveal it.
        let text = "PING 192.0.2.1 (192.0.2.1) 56(84) bytes of data.
64 bytes from 192.0.2.1: icmp_seq=1 ttl=63 time=0.412 ms
64 bytes from 192.0.2.1: icmp_seq=3 ttl=63 time=0.391 ms
64 bytes from 192.0.2.1: icmp_seq=3 ttl=63 time=0.399 ms (DUP!)

--- 192.0.2.1 ping statistics ---
4 packets transmitted, 2 received, +1 duplicates, 50% packet loss, time 3004ms
rtt min/avg/max/mdev = 0.391/0.401/0.412/0.010 ms
";
        let (ev, s) = run(Os::Linux, 4, text, true);
        assert_eq!(
            ev,
            [
                reply(1, 0.412, Some(63)),
                lost(2),
                reply(3, 0.391, Some(63)),
                lost(4)
            ]
        );
        assert_eq!((s.sent, s.received), (4, 2));
        assert_eq!(s.loss_pct(), 50.0);
    }

    #[test]
    fn linux_unreachable_and_ipv6() {
        let text = "PING 2001:db8::1(2001:db8::1) 56 data bytes
64 bytes from 2001:db8::1: icmp_seq=1 ttl=64 time=1.05 ms
From 2001:db8::fe icmp_seq=2 Destination unreachable: Address unreachable
";
        let (ev, _) = run(Os::Linux, 2, text, true);
        assert_eq!(ev[0], reply(1, 1.05, Some(64)));
        let PingEvent::Lost {
            seq: 2,
            reason: Some(r),
        } = &ev[1]
        else {
            panic!("{ev:?}")
        };
        assert!(r.contains("unreachable"), "{r}");
    }

    #[test]
    fn linux_busybox() {
        let text = "PING 192.0.2.1 (192.0.2.1): 56 data bytes
64 bytes from 192.0.2.1: seq=0 ttl=64 time=0.101 ms
64 bytes from 192.0.2.1: seq=1 ttl=64 time=0.092 ms

--- 192.0.2.1 ping statistics ---
2 packets transmitted, 2 packets received, 0% packet loss
round-trip min/avg/max = 0.092/0.096/0.101 ms
";
        let (ev, s) = run(Os::Linux, 2, text, true);
        assert_eq!(ev, [reply(1, 0.101, Some(64)), reply(2, 0.092, Some(64))]);
        assert_eq!((s.sent, s.received), (2, 2));
    }

    #[test]
    fn stopped_early_counts_only_what_was_sent() {
        let text = "64 bytes from 192.0.2.1: icmp_seq=1 ttl=64 time=1.0 ms\n";
        let (ev, s) = run(Os::Linux, 10, text, false);
        assert_eq!(ev, [reply(1, 1.0, Some(64))]);
        assert_eq!((s.sent, s.received), (1, 1));
    }

    #[test]
    fn windows_english() {
        let text = "\r
Pinging 192.0.2.1 with 32 bytes of data:\r
Reply from 192.0.2.1: bytes=32 time=1ms TTL=64\r
Reply from 192.0.2.1: bytes=32 time<1ms TTL=128\r
Request timed out.\r
Reply from 192.0.2.254: Destination host unreachable.\r
\r
Ping statistics for 192.0.2.1:\r
    Packets: Sent = 4, Received = 3, Lost = 1 (25% loss),\r
Approximate round trip times in milli-seconds:\r
    Minimum = 0ms, Maximum = 1ms, Average = 0ms\r
";
        let (ev, s) = run(Os::Windows, 4, text, true);
        assert_eq!(ev[0], reply(1, 1.0, Some(64)));
        assert_eq!(
            ev[1],
            PingEvent::Reply(Reply {
                seq: 2,
                rtt_ms: 1.0,
                below: true,
                ttl: Some(128)
            })
        );
        assert_eq!(
            ev[2],
            PingEvent::Lost {
                seq: 3,
                reason: Some("Request timed out.".into())
            }
        );
        assert_eq!(
            ev[3],
            PingEvent::Lost {
                seq: 4,
                reason: Some("Reply from 192.0.2.254: Destination host unreachable.".into())
            }
        );
        assert_eq!(ev.len(), 4);
        // MyTerm counts the unreachable reply as lost (Windows itself counts it as received).
        assert_eq!((s.sent, s.received), (4, 2));
    }

    #[test]
    fn windows_german() {
        let text = "
Ping wird ausgef\u{fffd}hrt f\u{fffd}r 192.0.2.1 mit 32 Bytes Daten:
Antwort von 192.0.2.1: Bytes=32 Zeit=3ms TTL=64
Antwort von 192.0.2.1: Bytes=32 Zeit<1ms TTL=64
Zeit\u{fffd}berschreitung der Anforderung.

Ping-Statistik f\u{fffd}r 192.0.2.1:
    Pakete: Gesendet = 3, Empfangen = 2, Verloren = 1
    (33% Verlust),
Ca. Zeitangaben in Millisek.:
    Minimum = 0ms, Maximum = 3ms, Mittelwert = 1ms
";
        let (ev, s) = run(Os::Windows, 3, text, true);
        assert_eq!(ev[0], reply(1, 3.0, Some(64)));
        assert!(matches!(
            ev[1],
            PingEvent::Reply(Reply {
                seq: 2,
                below: true,
                ..
            })
        ));
        assert_eq!(ev[2], lost(3));
        assert_eq!((s.sent, s.received), (3, 2));
    }

    #[test]
    fn windows_french() {
        let text = "
Envoi d\u{2019}une requ\u{ea}te 'Ping'  192.0.2.1 avec 32 octets de donn\u{e9}es :
R\u{e9}ponse de 192.0.2.1 : octets=32 temps=7 ms TTL=57
R\u{e9}ponse de 192.0.2.1 : octets=32 temps=8 ms TTL=57

Statistiques Ping pour 192.0.2.1:
    Paquets : envoy\u{e9}s = 2, re\u{e7}us = 2, perdus = 0 (perte 0%),
Dur\u{e9}e approximative des boucles en millisecondes :
    Minimum = 7ms, Maximum = 8ms, Moyenne = 7ms
";
        let (ev, s) = run(Os::Windows, 2, text, true);
        assert_eq!(ev, [reply(1, 7.0, Some(57)), reply(2, 8.0, Some(57))]);
        assert_eq!(
            (s.sent, s.received, s.min_ms, s.max_ms),
            (2, 2, Some(7.0), Some(8.0))
        );
    }

    #[test]
    fn windows_russian_code_page_garbled() {
        // cp866 bytes decoded as UTF-8: every Cyrillic letter is U+FFFD; only ASCII survives.
        let g = "\u{fffd}\u{fffd}\u{fffd}";
        let text = format!(
            "\n{g} {g} 192.0.2.1 {g} 32 {g}:\n{g} {g} 192.0.2.1: {g} {g}=32 {g}=15{g} TTL=118\n{g} {g} {g} {g}.\n\n{g} Ping {g} 192.0.2.1:\n    {g}: {g} = 2, {g} = 1, {g} = 1\n"
        );
        let (ev, s) = run(Os::Windows, 2, &text, true);
        assert_eq!(ev, [reply(1, 15.0, Some(118)), lost(2)]);
        assert_eq!((s.sent, s.received), (2, 1));
    }

    #[test]
    fn windows_ipv6_has_no_ttl() {
        let text = "
Pinging 2001:db8::1 with 32 bytes of data:
Reply from 2001:db8::1: time=2ms
Reply from 2001:db8::1: time<1ms
";
        let (ev, _) = run(Os::Windows, 2, text, true);
        assert_eq!(ev[0], reply(1, 2.0, None));
        assert!(matches!(
            ev[1],
            PingEvent::Reply(Reply {
                seq: 2,
                below: true,
                ttl: None,
                ..
            })
        ));
    }

    #[test]
    fn windows_unknown_host_reports_nothing_parsed() {
        let text = "Ping request could not find host nonexistent.invalid. Please check the name and try again.\n";
        let mut p = Parser::new(Os::Windows);
        assert!(text.lines().all(|l| p.line(l) == Line::Other));
    }

    #[test]
    fn command_lines_per_os() {
        let v4 = crate::validate::target("192.0.2.1").unwrap();
        let v6 = crate::validate::target("2001:db8::1").unwrap();
        let o = PingOptions {
            count: 5,
            wait_ms: 1500,
        };
        let mac = command(Os::Mac, &v4, o);
        assert!(mac.program.ends_with("ping"));
        assert_eq!(mac.args, ["-n", "-c", "5", "-W", "1500", "--", "192.0.2.1"]);
        assert!(command(Os::Mac, &v6, o).program.ends_with("ping6"));
        assert_eq!(
            command(Os::Linux, &v4, o).args,
            ["-n", "-c", "5", "-W", "2", "--", "192.0.2.1"]
        );
        let win = command(Os::Windows, &v4, o);
        assert!(win.program.to_ascii_uppercase().ends_with("PING.EXE"));
        assert_eq!(win.args, ["-n", "5", "-w", "1500", "192.0.2.1"]);
        assert!(!win.c_locale);
        // Clamped.
        let big = command(
            Os::Windows,
            &v4,
            PingOptions {
                count: 10_000,
                wait_ms: 1,
            },
        );
        assert_eq!(big.args[1], "100");
        assert_eq!(big.args[3], "500");
    }
}
