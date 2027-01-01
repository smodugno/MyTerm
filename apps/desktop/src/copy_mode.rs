//! vi-style keyboard copy mode and on-screen hints (TERM-117).
//!
//! The pure part here is deliberately free of GPUI and of the terminal session: it works on the visible rows'
//! text and cell/char indices, so it can be unit-tested without a pane. `terminal_view.rs` feeds it the current
//! snapshot and drives the clipboard, the view scrolling and the highlight overlay.
//!
//! Copy mode is entered only through the Leader layer (`Ctrl+Shift+Space` on Windows/Linux, `Cmd+;` on macOS);
//! while it is active every key is consumed and nothing reaches the PTY.

use unicode_width::UnicodeWidthChar;

/// The selection shape: one character (or a word/part) or whole lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViMode {
    Char,
    Line,
}

/// A movement that does not need the text, plus the text-driven word motions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    Up,
    Down,
    WordStart,
    WordEnd,
    PrevWord,
    LineStart,
    LineEnd,
    Top,
    Bottom,
}

/// A match on one visible row, with char offsets (the row text) and the label to type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hint {
    pub label: String,
    pub row: usize,
    pub start: usize,
    pub end: usize,
    pub text: String,
}

impl Hint {
    /// The cell columns the match covers (wide characters count as their width, combining marks as 0).
    pub fn cols(&self, line: &str) -> (usize, usize) {
        (col_of(line, self.start), col_of(line, self.end))
    }
}

/// A row's labelled matches, with the keys typed so far.
#[derive(Debug, Clone, Default)]
pub struct Hints {
    pub items: Vec<Hint>,
    typed: String,
}

impl Hints {
    /// Label every IP/URL/hash/path on the rows in order, 1-2 characters per label.
    pub fn new(lines: &[String]) -> Self {
        let mut found: Vec<(usize, usize, usize, String, Kind)> = Vec::new();
        for (row, line) in lines.iter().enumerate() {
            for (start, end, text, kind) in matches_in(line) {
                found.push((row, start, end, text, kind));
            }
        }
        found.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then(a.1.cmp(&b.1))
                .then_with(|| b.4.priority().cmp(&a.4.priority()))
                .then_with(|| (b.2 - b.1).cmp(&(a.2 - a.1)))
        });
        let mut items: Vec<Hint> = Vec::new();
        for (row, start, end, text, _) in found {
            if items
                .iter()
                .any(|h| h.row == row && !(end <= h.start || start >= h.end))
            {
                continue;
            }
            items.push(Hint {
                label: String::new(),
                row,
                start,
                end,
                text,
            });
        }
        let labels = labels_for(items.len());
        for (h, label) in items.iter_mut().zip(labels) {
            h.label = label;
        }
        Self {
            items,
            typed: String::new(),
        }
    }

    /// Type one character: returns the item text when the label is complete, and keeps the prefix otherwise.
    /// A key that is not a prefix of any label clears the pending label (nothing matches it).
    pub fn press(&mut self, ch: char) -> Option<String> {
        if !ch.is_alphanumeric() {
            return None;
        }
        self.typed.push(ch);
        if let Some(h) = self.items.iter().find(|h| h.label == self.typed) {
            let text = h.text.clone();
            self.typed.clear();
            return Some(text);
        }
        if !self.items.iter().any(|h| h.label.starts_with(&self.typed)) {
            self.typed.clear();
        }
        None
    }

    pub fn cancel(&mut self) {
        self.typed.clear();
    }

    pub fn pending(&self) -> &str {
        &self.typed
    }
}

/// 26 single labels, then two-character combinations, so any visible count up to 26*27 fits.
fn labels_for(n: usize) -> Vec<String> {
    const ALPHABET: &[char] = &[
        'a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', 'q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o',
        'p', 'z', 'x', 'c', 'v', 'b', 'n', 'm',
    ];
    let mut labels = Vec::with_capacity(n);
    for c in ALPHABET {
        if labels.len() == n {
            break;
        }
        labels.push(c.to_string());
    }
    let mut i = 0usize;
    while labels.len() < n {
        let a = ALPHABET[i % ALPHABET.len()];
        let b = ALPHABET[(i / ALPHABET.len()) % ALPHABET.len()];
        labels.push(format!("{a}{b}"));
        i += 1;
    }
    labels.truncate(n);
    labels
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Url,
    Ipv6,
    Ipv4,
    Hash,
    Path,
}

impl Kind {
    fn priority(self) -> u8 {
        match self {
            Kind::Url => 0,
            Kind::Ipv6 => 1,
            Kind::Ipv4 => 2,
            Kind::Hash => 3,
            Kind::Path => 4,
        }
    }
}

fn find_hints_in_line(line: &str) -> Vec<(usize, usize, String, Kind)> {
    let mut out: Vec<(usize, usize, String, Kind)> = Vec::new();
    for (caps, kind) in [
        (url().captures(line), Kind::Url),
        (ipv6().captures(line), Kind::Ipv6),
        (ipv4().captures(line), Kind::Ipv4),
        (hash().captures(line), Kind::Hash),
        (win_path().captures(line), Kind::Path),
        (rel_path().captures(line), Kind::Path),
        (posix_path().captures(line), Kind::Path),
    ] {
        let Some(caps) = caps else { continue };
        for m in caps.iter() {
            let Some(m) = m else { continue };
            if m.start() == m.end() {
                continue;
            }
            if matches!(kind, Kind::Path) && m.start() == 0 {
                // The empty alternative matches everywhere; only real paths are kept.
                continue;
            }
            let text = m.as_str().to_string();
            if kind == Kind::Path && !starts_a_path(line, m.start()) {
                continue;
            }
            let kind = match kind {
                Kind::Ipv6 if !looks_like_ipv6(&text) => continue,
                _ => kind,
            };
            let start = line[..m.start()].chars().count();
            let end = start + text.chars().count();
            out.push((start, end, text, kind));
        }
    }
    out
}

/// Every match on a row, sorted by start and priority; the caller drops overlaps.
fn matches_in(line: &str) -> Vec<(usize, usize, String, Kind)> {
    let mut found = find_hints_in_line(line);
    found.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| b.3.priority().cmp(&a.3.priority()))
    });
    found
}

fn col_of(line: &str, char_index: usize) -> usize {
    line.chars()
        .take(char_index)
        .map(|c| UnicodeWidthChar::width(c).unwrap_or(0))
        .sum()
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn word_chars(line: &str) -> Vec<char> {
    line.chars().collect()
}

/// The start of the next word at/after `from` (vi `w`), crossing to the next line when needed.
fn next_word_start(chars: &[char], from: usize) -> usize {
    let mut i = from;
    while i < chars.len() && is_word(chars[i]) {
        i += 1;
    }
    while i < chars.len() && !is_word(chars[i]) {
        i += 1;
    }
    while i < chars.len() && is_word(chars[i]) {
        i += 1;
    }
    let mut start = i;
    while start > from && start > 0 && is_word(chars[start - 1]) {
        start -= 1;
    }
    start.min(chars.len().saturating_sub(1))
}

/// The start of the previous word before `from` (vi `b`).
fn prev_word_start(chars: &[char], from: usize) -> usize {
    let mut i = from;
    while i > 0 && !is_word(chars[i - 1]) {
        i -= 1;
    }
    while i > 0 && is_word(chars[i - 1]) {
        i -= 1;
    }
    i
}

/// The last character of the next word (vi `e`).
fn next_word_end(chars: &[char], from: usize) -> usize {
    let mut i = from;
    while i < chars.len() && !is_word(chars[i]) {
        i += 1;
    }
    while i < chars.len() && is_word(chars[i]) {
        i += 1;
    }
    i.saturating_sub(1).min(chars.len().saturating_sub(1))
}

fn slice(line: &str, start: usize, end: usize) -> String {
    line.chars()
        .skip(start)
        .take(end.saturating_sub(start))
        .collect()
}

fn row_len(line: &str) -> usize {
    line.chars().count()
}

/// The selected text in char/row coordinates, in reading order. `None` without an anchor.
pub fn selection_text(
    mode: ViMode,
    anchor: (usize, usize),
    cursor: (usize, usize),
    lines: &[String],
) -> Option<String> {
    let (ar, ac) = anchor;
    let (cr, cc) = cursor;
    let (top, bottom, left, right) = if (ar, ac) <= (cr, cc) {
        (ar, cr, ac, cc)
    } else {
        (cr, ar, cc, ac)
    };
    if top >= lines.len() || bottom >= lines.len() {
        return None;
    }
    if mode == ViMode::Line {
        let mut out: Vec<&str> = Vec::new();
        for line in &lines[top..=bottom] {
            out.push(line.trim_end());
        }
        return Some(out.join("\n"));
    }
    if top == bottom {
        let line = lines.get(top)?;
        return Some(slice(line, left, right + 1).trim_end().to_string());
    }
    let mut out: Vec<String> = Vec::new();
    if let Some(first) = lines.get(top) {
        out.push(slice(first, left, row_len(first)).trim_end().to_string());
    }
    for line in &lines[(top + 1)..bottom] {
        out.push(line.trim_end().to_string());
    }
    if let Some(last) = lines.get(bottom) {
        out.push(slice(last, 0, right + 1).trim_end().to_string());
    }
    Some(out.join("\n"))
}

/// vi-style copy state over the visible rows. Rows/cols are viewport coordinates (0,0 = top-left cell); the
/// caller refreshes `lines` and re-bases on a scroll with [`ViCopy::scroll`].
#[derive(Debug, Clone)]
pub struct ViCopy {
    cursor: (usize, usize),
    anchor: Option<(usize, usize)>,
    mode: ViMode,
    hints: Option<Hints>,
}

impl ViCopy {
    pub fn new(cursor: (usize, usize)) -> Self {
        Self {
            cursor,
            anchor: None,
            mode: ViMode::Char,
            hints: None,
        }
    }

    pub fn cursor(&self) -> (usize, usize) {
        self.cursor
    }

    /// The selection anchor (the start), for the highlight overlay; `None` when nothing is selected.
    pub fn anchor(&self) -> Option<(usize, usize)> {
        self.anchor
    }

    pub fn mode(&self) -> ViMode {
        self.mode
    }

    pub fn has_selection(&self) -> bool {
        self.anchor.is_some()
    }

    pub fn hints(&self) -> Option<&Hints> {
        self.hints.as_ref()
    }

    /// Start (or retarget) the selection: `v` character-wise, `V` line-wise.
    pub fn start(&mut self, line: bool, lines: &[String]) {
        self.mode = if line { ViMode::Line } else { ViMode::Char };
        if line {
            self.cursor = (self.cursor.0, 0);
            self.anchor = Some((self.cursor.0, 0));
        } else {
            self.anchor = Some(self.cursor);
        }
        let _ = lines;
    }

    /// Move the cursor (and therefore the selection edge). Clamps to the viewport and the row text.
    pub fn move_motion(&mut self, motion: Motion, lines: &[String], view: (usize, usize)) {
        let (rows, _) = view;
        let (r, c) = self.cursor;
        let line_at = |row: usize| lines.get(row).map(String::as_str).unwrap_or("");
        let (nr, nc) = match motion {
            Motion::Left => (r, c.saturating_sub(1)),
            Motion::Right => (r, (c + 1).min(row_len(line_at(r)).saturating_sub(1))),
            Motion::Up => (r.saturating_sub(1), c),
            Motion::Down => ((r + 1).min(rows.saturating_sub(1)), c),
            Motion::LineStart => (r, 0),
            Motion::LineEnd => (r, row_len(line_at(r)).saturating_sub(1)),
            Motion::Top => (0, 0),
            Motion::Bottom => (
                rows.saturating_sub(1),
                row_len(line_at(rows.saturating_sub(1))).saturating_sub(1),
            ),
            Motion::WordStart => {
                let chars = word_chars(line_at(r));
                let target = next_word_start(&chars, c + 1);
                if target == 0 && c + 1 >= chars.len() && r + 1 < rows {
                    (r + 1, 0)
                } else {
                    (r, target)
                }
            }
            Motion::WordEnd => {
                let chars = word_chars(line_at(r));
                let target = next_word_end(&chars, c + 1);
                if target == 0 && c + 1 >= chars.len() && r + 1 < rows {
                    (r + 1, 0)
                } else {
                    (r, target)
                }
            }
            Motion::PrevWord => {
                let chars = word_chars(line_at(r));
                let target = prev_word_start(&chars, c);
                if target == 0 && c > 0 && r > 0 {
                    let prev = word_chars(line_at(r - 1));
                    (r - 1, prev.len().saturating_sub(1))
                } else {
                    (r, target)
                }
            }
        };
        let nc = if self.mode == ViMode::Line {
            0
        } else {
            nc.min(row_len(line_at(nr)).saturating_sub(1))
        };
        self.cursor = (nr.min(rows.saturating_sub(1)), nc);
    }

    /// Shift the cursor and anchor when the viewport scrolls by `delta` rows (positive = content moved down,
    /// i.e. the view scrolled up into the scrollback), so the cursor stays on the same text.
    pub fn scroll(&mut self, delta: isize, view: (usize, usize)) {
        let (rows, _) = view;
        let shift = |row: usize| {
            if rows == 0 {
                0
            } else {
                (row as isize)
                    .saturating_add(delta)
                    .clamp(0, rows as isize - 1) as usize
            }
        };
        self.cursor.0 = shift(self.cursor.0);
        if let Some((ar, ac)) = self.anchor {
            self.anchor = Some((shift(ar), ac));
        }
    }

    /// The selected text, or `None` when nothing is selected. Line mode trims each line's end; character mode
    /// trims the ends of the first/last row and joins rows with `\n`.
    pub fn text(&self, lines: &[String]) -> Option<String> {
        let anchor = self.anchor?;
        selection_text(self.mode, anchor, self.cursor, lines)
    }

    pub fn set_hints(&mut self, hints: Hints) {
        self.hints = Some(hints);
    }

    pub fn press_hint(&mut self, ch: char) -> Option<String> {
        self.hints.as_mut()?.press(ch)
    }

    pub fn cancel_hints(&mut self) {
        if let Some(h) = self.hints.as_mut() {
            h.cancel();
        }
    }
}

// Detection patterns. URL first so its path is not also reported as a path; IPv6 before IPv4 so the addresses
// are not split; hashes after the addresses; paths last and non-overlapping.

static URL: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
static IPV6: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
static IPV4: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
static HASH: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
static WIN_PATH: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
static REL_PATH: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
static POSIX_PATH: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();

fn url() -> &'static regex::Regex {
    URL.get_or_init(|| regex::Regex::new(r#"(?i)\b(?:https?|ftp)://[^\s<>\"'`]+"#).expect("url"))
}

fn ipv6() -> &'static regex::Regex {
    IPV6.get_or_init(|| {
        regex::Regex::new(r"\b(?:[0-9a-fA-F]{0,4}:){2,7}[0-9a-fA-F:]*\b").expect("ipv6")
    })
}

fn ipv4() -> &'static regex::Regex {
    IPV4.get_or_init(|| {
        regex::Regex::new(
            r"\b(?:(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\.){3}(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\b",
        )
        .expect("ipv4")
    })
}

fn hash() -> &'static regex::Regex {
    HASH.get_or_init(|| regex::Regex::new(r"\b[0-9a-fA-F]{7,64}\b").expect("hash"))
}

fn win_path() -> &'static regex::Regex {
    WIN_PATH.get_or_init(|| {
        regex::Regex::new(
            r#"(?:[A-Za-z]:[\\/][^\s:*?\"<>|]+|\\\\[^\s/\\:*?\"<>|]+\\[^\s/\\:*?\"<>|]+)"#,
        )
        .expect("win path")
    })
}

fn rel_path() -> &'static regex::Regex {
    REL_PATH.get_or_init(|| regex::Regex::new(r#"(?:\.\.?\/)[^\s:*?\"<>|]+"#).expect("rel path"))
}

fn posix_path() -> &'static regex::Regex {
    POSIX_PATH.get_or_init(|| {
        regex::Regex::new(r#"(?:/[^\s:*?\"<>|]*[^\s/:*?\"<>|])?(?:/[^\s:*?\"<>|]+)*"#)
            .expect("posix path")
    })
}

fn starts_a_path(line: &str, start: usize) -> bool {
    match line[..start].chars().last() {
        None => true,
        Some(c) => !(c.is_alphanumeric() || c == '_' || c == ':' || c == '/'),
    }
}

fn looks_like_ipv6(text: &str) -> bool {
    if !text.chars().all(|c| c.is_ascii_hexdigit() || c == ':') || !text.contains(':') {
        return false;
    }
    let parts: Vec<&str> = text.split(':').collect();
    let numeric_time = parts.len() == 3
        && parts
            .iter()
            .all(|p| p.len() <= 2 && p.chars().all(|c| c.is_ascii_digit()))
        && parts
            .iter()
            .filter_map(|p| p.parse::<u32>().ok())
            .all(|v| v <= 59)
        && parts[0].parse::<u32>().map(|v| v <= 23).unwrap_or(false);
    if numeric_time {
        return false;
    }
    parts.len() >= 2
        && parts
            .iter()
            .all(|p| p.is_empty() || p.chars().all(|c| c.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines<const N: usize>(items: [&str; N]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn vi_movements_clamp_and_extend_the_selection() {
        let rows = lines(["hello world", "second line"]);
        let mut c = ViCopy::new((0, 0));
        c.start(false, &rows);
        for _ in 0..10 {
            c.move_motion(Motion::Right, &rows, (2, 11));
        }
        assert_eq!(c.cursor(), (0, 10), "clamped to the last char");
        c.move_motion(Motion::Down, &rows, (2, 11));
        assert_eq!(c.cursor(), (1, 10));
        c.move_motion(Motion::Left, &rows, (2, 11));
        assert_eq!(c.cursor(), (1, 9));
        assert_eq!(
            c.text(&rows).as_deref(),
            Some("hello world\nsecond lin"),
            "char selection runs from the anchor to the cursor"
        );
    }

    #[test]
    fn linewise_selection_copies_whole_rows() {
        let rows = lines(["alpha", "beta", "gamma"]);
        let mut c = ViCopy::new((1, 3));
        c.start(true, &rows);
        c.move_motion(Motion::Down, &rows, (3, 5));
        assert_eq!(c.mode(), ViMode::Line);
        assert_eq!(c.text(&rows).as_deref(), Some("beta\ngamma"));
    }

    #[test]
    fn word_and_line_motions() {
        let rows = lines(["one two three", "next line here"]);
        let mut c = ViCopy::new((0, 0));
        c.move_motion(Motion::WordStart, &rows, (2, 15));
        assert_eq!(c.cursor(), (0, 4), "w jumps to the next word");
        c.move_motion(Motion::WordEnd, &rows, (2, 15));
        assert_eq!(c.cursor(), (0, 6), "e jumps to the word end");
        c.move_motion(Motion::PrevWord, &rows, (2, 15));
        assert_eq!(c.cursor(), (0, 4), "b jumps back to the word start");
        c.move_motion(Motion::LineEnd, &rows, (2, 15));
        assert_eq!(c.cursor(), (0, 12));
        c.move_motion(Motion::Top, &rows, (2, 15));
        assert_eq!(c.cursor(), (0, 0));
        c.move_motion(Motion::Bottom, &rows, (2, 15));
        assert_eq!(c.cursor(), (1, 13), "G is the last char of the last row");
    }

    #[test]
    fn scrolling_keeps_the_cursor_on_the_same_text() {
        let rows = lines(["one", "two", "three", "four"]);
        let mut c = ViCopy::new((0, 0));
        c.start(false, &rows);
        c.move_motion(Motion::Right, &rows, (4, 3));
        assert_eq!(c.text(&rows).as_deref(), Some("on"));
        c.scroll(1, (4, 3));
        assert_eq!(c.cursor(), (1, 1), "the same row is now one lower");
        assert_eq!(
            c.text(&rows).as_deref(),
            Some("tw"),
            "the selection follows"
        );
        c.scroll(-1, (4, 3));
        assert_eq!(c.cursor(), (0, 1));
        assert_eq!(c.text(&rows).as_deref(), Some("on"));
    }

    #[test]
    fn hints_label_urls_ips_hashes_and_paths() {
        let rows = lines([
            "connect 203.0.113.7:22 and https://example.com/a/b?q=1 then",
            "repo deadbeefcafebabe1234567890abcdef and C:\\Users\\me\\file.txt",
            "v6 at 2001:db8::1 and ./config/local.yml",
        ]);
        let h = Hints::new(&rows);
        let texts: Vec<&str> = h.items.iter().map(|i| i.text.as_str()).collect();
        assert!(texts.contains(&"203.0.113.7"), "ipv4: {texts:?}");
        assert!(
            texts.contains(&"https://example.com/a/b?q=1"),
            "url: {texts:?}"
        );
        assert!(
            texts.iter().any(|t| t.contains("deadbeefcafebabe")),
            "hash: {texts:?}"
        );
        assert!(
            texts.contains(&r"C:\Users\me\file.txt"),
            "windows path: {texts:?}"
        );
        assert!(texts.contains(&"2001:db8::1"), "ipv6: {texts:?}");
        assert!(
            texts.contains(&"./config/local.yml"),
            "relative path: {texts:?}"
        );
        for w in h.items.windows(2) {
            assert_ne!(w[0].label, w[1].label, "labels are unique");
        }
        for item in &h.items {
            assert!(!item.label.is_empty() && item.label.chars().count() <= 2);
        }
    }

    #[test]
    fn hint_labels_are_one_or_two_chars_and_typing_copies_the_item() {
        let rows = lines(["see https://a.example/1 and 2001:db8::2 now"]);
        let h = Hints::new(&rows);
        assert!(h.items.len() >= 2);
        for item in &h.items {
            let text = item.text.clone();
            let label: Vec<char> = item.label.chars().collect();
            assert!(label.len() == 1 || label.len() == 2, "label length");
            // Type the label character by character; the item is copied exactly when the label completes.
            let mut probe = Hints::new(&rows);
            let mut got = None;
            for ch in &label {
                got = probe.press(*ch);
            }
            assert_eq!(
                got.as_deref(),
                Some(text.as_str()),
                "label {label:?} copies {text:?}"
            );
        }
    }

    #[test]
    fn a_typing_that_matches_nothing_clears_the_prefix() {
        let rows = lines(["https://a.example/x"]);
        let mut h = Hints::new(&rows);
        // A key that is not a prefix of any label clears the pending label.
        assert!(h.press('Z').is_none());
        assert_eq!(h.pending(), "");
        // The real label still works after the miss.
        let label: Vec<char> = h.items[0].label.chars().collect();
        let mut got = None;
        for ch in &label {
            got = h.press(*ch);
        }
        assert_eq!(got.as_deref(), Some("https://a.example/x"));
    }
}
