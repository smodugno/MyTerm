//! Plain-text link detection (TERM-107): URLs, absolute file paths and IPv4/IPv6 addresses in ordinary output.
//!
//! The scan is pure and bounded: it splits a line into tokens at whitespace and quotes, trims sentence punctuation
//! and brackets, and classifies each token in a fixed order (URL, file path, IPv6, IPv4). It never invents a target:
//! a URL must be `http://` or `https://` with a non-empty host part, a path must be absolute (Unix `/…` or a Windows
//! drive path `C:\…` / `C:/…`, never a UNC share), and an address must parse as exactly one IPv4 or IPv6 address.
//! Nothing here opens, resolves or touches the network; the policy is in [`crate::links`].

/// What kind of item was found in plain text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkKind {
    /// A `http://` or `https://` address.
    Url,
    /// An absolute file path (Unix or Windows drive path).
    FilePath,
    /// An IPv4 address (with an optional `:port` left outside the span).
    Ipv4,
    /// An IPv6 address (the inside of `[addr]:port` when bracketed, with an optional `%zone`).
    Ipv6,
}

/// One detected item: the byte range in the scanned text and its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: LinkKind,
}

/// Longest item accepted (characters and bytes), matching the OSC 8 link cap's shape.
const MAX_ITEM: usize = 2048;

/// Every link item in `text`, in order and without overlap.
pub fn scan(text: &str) -> Vec<Span> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < text.len() {
        // Skip token separators.
        while i < text.len() {
            let ch = text[i..].chars().next().unwrap_or('\0');
            if !is_sep(ch) {
                break;
            }
            i += ch.len_utf8();
        }
        if i >= text.len() {
            break;
        }
        let start = i;
        while i < text.len() {
            let ch = text[i..].chars().next().unwrap_or('\0');
            if is_sep(ch) {
                break;
            }
            i += ch.len_utf8();
        }
        if let Some((s, e, kind)) = classify(&text[start..i]) {
            out.push(Span {
                start: start + s,
                end: start + e,
                kind,
            });
        }
    }
    out
}

/// Whitespace and characters that always delimit a token in terminal output.
fn is_sep(ch: char) -> bool {
    ch.is_whitespace() || matches!(ch, '"' | '\'' | '<' | '>' | '`' | '|')
}

/// Classifies one token; returns the byte range within it that is the item (surrounding brackets and trailing
/// punctuation excluded) and its kind.
fn classify(token: &str) -> Option<(usize, usize, LinkKind)> {
    if token.is_empty() || token.len() > MAX_ITEM {
        return None;
    }
    // A bracketed IPv6 address, optionally followed by `:port`: [2001:db8::1]:443. The brackets are not part of the
    // address; the port is left outside the detected span. Sentence punctuation and unmatched closing wrappers after
    // the address are outside the span too; any other trailing text makes the token not a link.
    if let Some(rest) = token.strip_prefix('[')
        && let Some(close) = rest.find(']')
        && is_ipv6(&rest[..close])
    {
        let mut after = &rest[close + 1..];
        loop {
            let trimmed = after.trim_end_matches(['.', ',', ';', '!', '?', ')', '}']);
            if trimmed.len() == after.len() {
                break;
            }
            after = trimmed;
        }
        if after.is_empty()
            || after.strip_prefix(':').is_some_and(|p| {
                !p.is_empty() && p.len() <= 5 && p.bytes().all(|b| b.is_ascii_digit())
            })
        {
            return Some((1, 1 + close, LinkKind::Ipv6));
        }
        return None;
    }

    let (s, e) = trim_token(token);
    if s >= e {
        return None;
    }
    let cand = &token[s..e];
    if cand.is_empty() || cand.len() > MAX_ITEM {
        return None;
    }

    // 1. URL: only http:// and https:// (never file:, javascript:, ftp: or a custom scheme).
    let is_http = cand
        .get(..7)
        .is_some_and(|p| p.eq_ignore_ascii_case("http://"))
        && cand.len() > 7;
    let is_https = cand
        .get(..8)
        .is_some_and(|p| p.eq_ignore_ascii_case("https://"))
        && cand.len() > 8;
    if (is_http || is_https) && !cand.chars().any(char::is_control) {
        return Some((s, e, LinkKind::Url));
    }

    // 2. Absolute file path.
    if is_unix_abs(cand) || is_windows_abs(cand) {
        return Some((s, e, LinkKind::FilePath));
    }

    // 3. IPv6 address.
    if is_ipv6(cand) {
        return Some((s, e, LinkKind::Ipv6));
    }

    // 4. IPv4 address, optionally immediately followed by `:port` (the port is left outside the span).
    if is_ipv4(cand) {
        return Some((s, e, LinkKind::Ipv4));
    }
    if let Some((host, port)) = cand.split_once(':')
        && !port.is_empty()
        && port.len() <= 5
        && port.bytes().all(|b| b.is_ascii_digit())
        && is_ipv4(host)
    {
        return Some((s, s + host.len(), LinkKind::Ipv4));
    }
    None
}

/// Trims leading opening brackets and trailing punctuation (and closing brackets that have no opening one inside),
/// keeping the colons of an IPv6 address that ends in `::`.
fn trim_token(token: &str) -> (usize, usize) {
    let mut s = 0usize;
    let mut e = token.len();
    loop {
        if s < e {
            let first = token[s..e].chars().next().unwrap_or('\0');
            if matches!(first, '(' | '[' | '{') {
                s += first.len_utf8();
                continue;
            }
        }
        if s < e {
            let t = &token[s..e];
            let last = t.chars().next_back().unwrap_or('\0');
            if matches!(last, '.' | ',' | ';' | '!' | '?') {
                e -= last.len_utf8();
                continue;
            }
            if last == ':' && !t.ends_with("::") {
                e -= 1;
                continue;
            }
            if matches!(last, ')' | ']' | '}') {
                let (open, close) = match last {
                    ')' => ('(', ')'),
                    ']' => ('[', ']'),
                    _ => ('{', '}'),
                };
                if t.matches(open).count() < t.matches(close).count() {
                    e -= last.len_utf8();
                    continue;
                }
            }
        }
        break;
    }
    (s, e)
}

fn is_unix_abs(s: &str) -> bool {
    s.len() >= 2
        && s.starts_with('/')
        && !s.starts_with("//")
        && s.len() <= MAX_ITEM
        && !s.chars().any(char::is_control)
}

fn is_windows_abs(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 4
        && b[0].is_ascii_alphabetic()
        && b[1] == b':'
        && matches!(b[2], b'\\' | b'/')
        && s.len() <= MAX_ITEM
        && !s.chars().any(char::is_control)
}

/// Exactly four decimal octets, each 0..=255, without leading zeros.
fn is_ipv4(s: &str) -> bool {
    let mut parts = 0usize;
    for p in s.split('.') {
        parts += 1;
        if parts > 4 || p.is_empty() || p.len() > 3 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        if p.len() > 1 && p.starts_with('0') {
            return false;
        }
        if p.parse::<u16>().map_or(true, |n| n > 255) {
            return false;
        }
    }
    parts == 4
}

/// An IPv6 address: eight 16-bit groups (or fewer with one `::`), hex digits only, optional `%zone` and an
/// embedded IPv4 tail. At least one hex digit is required, so a bare `::` in prose is not an address.
fn is_ipv6(s: &str) -> bool {
    let addr = match s.split_once('%') {
        Some((a, zone)) => {
            if zone.is_empty()
                || !zone
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
            {
                return false;
            }
            a
        }
        None => s,
    };
    if addr.len() < 3
        || addr.len() > 45
        || !addr
            .chars()
            .all(|c| c.is_ascii_hexdigit() || c == ':' || c == '.')
        || !addr.contains(':')
        || !addr.chars().any(|c| c.is_ascii_hexdigit())
    {
        return false;
    }
    let count = |part: &str, allow_v4: bool| -> Option<usize> {
        if part.is_empty() {
            return Some(0);
        }
        let groups: Vec<&str> = part.split(':').collect();
        let mut n = 0usize;
        for (i, g) in groups.iter().enumerate() {
            if g.is_empty() {
                return None;
            }
            if g.contains('.') {
                if !allow_v4 || i + 1 != groups.len() || !is_ipv4(g) {
                    return None;
                }
                n += 2;
            } else {
                if g.len() > 4 || !g.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return None;
                }
                n += 1;
            }
        }
        Some(n)
    };
    match addr.split_once("::") {
        Some((head, tail)) => {
            if tail.contains("::") {
                return false;
            }
            let (Some(h), Some(t)) = (count(head, false), count(tail, true)) else {
                return false;
            };
            h + t <= 7
        }
        None => count(addr, true) == Some(8),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<(LinkKind, &str)> {
        scan(text)
            .into_iter()
            .map(|s| (s.kind, &text[s.start..s.end]))
            .collect()
    }

    /// TERM-107 acceptance 1: the positive corpus (URLs, absolute paths, IPv4 and IPv6) is detected whole.
    #[test]
    fn the_positive_corpus_is_detected_completely() {
        let url = "https://MyTerm.org/news/rdp-in-a-tab";
        assert_eq!(
            kinds(&format!("see {url}. and (http://example.test/a_(b)) done")),
            vec![
                (LinkKind::Url, url),
                (LinkKind::Url, "http://example.test/a_(b)")
            ]
        );
        assert_eq!(
            kinds("<https://a.test/q?x=1&y=2>"),
            vec![(LinkKind::Url, "https://a.test/q?x=1&y=2")]
        );
        assert_eq!(
            kinds("HTTP://Example.com/path"),
            vec![(LinkKind::Url, "HTTP://Example.com/path")]
        );

        // Absolute paths, Unix and Windows, with sentence punctuation and brackets around them.
        assert_eq!(
            kinds("open /etc/nginx/nginx.conf: line 3"),
            vec![(LinkKind::FilePath, "/etc/nginx/nginx.conf")]
        );
        assert_eq!(
            kinds("cat /usr/local/bin/tool, /var/log/syslog and /tmp/my_file-2.0.tar.gz"),
            vec![
                (LinkKind::FilePath, "/usr/local/bin/tool"),
                (LinkKind::FilePath, "/var/log/syslog"),
                (LinkKind::FilePath, "/tmp/my_file-2.0.tar.gz"),
            ]
        );
        assert_eq!(
            kinds("saved to C:\\Users\\me\\notes.txt and D:/data/set.csv."),
            vec![
                (LinkKind::FilePath, "C:\\Users\\me\\notes.txt"),
                (LinkKind::FilePath, "D:/data/set.csv"),
            ]
        );
        assert_eq!(
            kinds("(/home/user/readme.md)"),
            vec![(LinkKind::FilePath, "/home/user/readme.md")]
        );

        // IPv4 addresses, also with a port (the port stays outside the detected span).
        assert_eq!(
            kinds("ping 192.168.1.1 ok, relay 10.0.0.1:22, local 127.0.0.1 and 255.255.255.255."),
            vec![
                (LinkKind::Ipv4, "192.168.1.1"),
                (LinkKind::Ipv4, "10.0.0.1"),
                (LinkKind::Ipv4, "127.0.0.1"),
                (LinkKind::Ipv4, "255.255.255.255"),
            ]
        );

        // IPv6 addresses: compressed, full, loopback, with a zone and in brackets with a port.
        assert_eq!(
            kinds("relay 2001:db8::1, local ::1, link fe80::1%eth0 and listen [2001:db8::1]:443."),
            vec![
                (LinkKind::Ipv6, "2001:db8::1"),
                (LinkKind::Ipv6, "::1"),
                (LinkKind::Ipv6, "fe80::1%eth0"),
                (LinkKind::Ipv6, "2001:db8::1"),
            ]
        );
        assert_eq!(
            kinds("full 2001:db8:85a3:0000:0000:8a2e:0370:7334 and ::ffff:192.0.2.1"),
            vec![
                (LinkKind::Ipv6, "2001:db8:85a3:0000:0000:8a2e:0370:7334"),
                (LinkKind::Ipv6, "::ffff:192.0.2.1"),
            ]
        );
        assert_eq!(
            kinds("sentence end 2001:db8::."),
            vec![(LinkKind::Ipv6, "2001:db8::")]
        );

        // A line with all kinds together.
        assert_eq!(
            kinds("GET https://a.test/x from 10.1.2.3 -> /var/log/a.log via fe80::2"),
            vec![
                (LinkKind::Url, "https://a.test/x"),
                (LinkKind::Ipv4, "10.1.2.3"),
                (LinkKind::FilePath, "/var/log/a.log"),
                (LinkKind::Ipv6, "fe80::2"),
            ]
        );
    }

    /// TERM-107 acceptance 1: nothing in the negative corpus is detected.
    #[test]
    fn the_negative_corpus_is_not_detected() {
        for bad in [
            "plain words only",
            "javascript:alert(1)",
            "file:///etc/passwd",
            "ssh://host",
            "ftp://x.test",
            "https://",
            "http://",
            "ssh host.example.com",
            "src/main.rs",
            "./configure",
            "../secret.txt",
            "relative/path.txt",
            "and/or",
            "12/05/2026",
            "/",
            "//server/share/file.txt",
            "v1.2.3",
            "1.2.3",
            "1.2.3.4.5",
            "999.1.1.1",
            "192.168.1",
            "01.2.3.4",
            "12:34:56",
            "aa:bb:cc:dd:ee:ff",
            "dead:beef",
            ":::",
            "::",
            "C:",
            "C:relative",
            "example.com",
            "100%",
            "[2001:db8::1]text",
            "[2001:db8::1]:",
            "[2001:db8::1]:abc",
            "[2001:db8::1]:123456",
        ] {
            assert_eq!(kinds(bad), vec![], "{bad}");
        }
    }

    #[test]
    fn spans_are_byte_ranges_in_order() {
        let text = "a https://a.test/x b 10.0.0.1 c /tmp/x";
        let spans = scan(text);
        assert_eq!(spans.len(), 3);
        assert!(
            spans.windows(2).all(|w| w[0].end <= w[1].start),
            "{spans:?}"
        );
        for s in spans {
            assert!(text.is_char_boundary(s.start) && text.is_char_boundary(s.end));
        }
    }

    /// TERM-107 acceptance 4: detection is one bounded pass over the visible row text (the UI calls it only on hover
    /// or click, never per frame); a full 200-column mixed line scans far inside the 8.3 ms frame budget.
    #[test]
    fn scanning_a_full_row_stays_inside_the_frame_budget() {
        let mut line = String::new();
        let mut expected = 0usize;
        while line.len() < 200 {
            line.push_str(
                "see https://a.test/docs and /var/log/syslog at 192.168.1.1 or 2001:db8::1; ",
            );
            expected += 4;
        }
        let mut samples = Vec::with_capacity(200);
        for _ in 0..200 {
            let t = std::time::Instant::now();
            let spans = scan(&line);
            samples.push(t.elapsed());
            assert_eq!(spans.len(), expected, "four items per repeated segment");
        }
        samples.sort();
        let p99 = samples[samples.len() * 99 / 100];
        assert!(
            p99 < std::time::Duration::from_millis(8),
            "p99 on a full row: {p99:?}"
        );
    }
}
