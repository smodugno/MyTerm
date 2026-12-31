//! Scrollback search (TERM-006) on top of `alacritty_terminal`'s lazy-DFA regex search.
//!
//! Work is bounded so a search never stalls the UI thread or the PTY thread for long:
//! - the scrollback itself is capped ([`crate::SCROLLBACK_LINES`]), so a full scan is O(10k lines);
//! - counting stops at [`MAX_MATCHES`] (the UI shows "1000+");
//! - highlighting scans only the viewport plus [`HIGHLIGHT_MARGIN`] lines, never the whole history;
//! - the pattern length is capped and the DFA has alacritty's size limits (a too-complex regex is an error, not a hang).

use crate::cold_tier::ColdTier;
use crate::{Listener, Session};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Boundary, Column, Direction, Line, Point, Side};
use alacritty_terminal::term::Term;
use alacritty_terminal::term::search::{Match, RegexSearch};
use std::fmt;
use std::sync::atomic::Ordering;

/// Matches counted per search; past this the count reads "1000+".
pub const MAX_MATCHES: usize = 1000;
/// Longest accepted query, in bytes.
pub const MAX_QUERY_LEN: usize = 1024;
/// Lines above and below the viewport scanned for highlights (catches matches that wrap into view).
const HIGHLIGHT_MARGIN: i32 = 16;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SearchOptions {
    /// Off (default): "error" matches "ERROR" and "Error".
    pub case_sensitive: bool,
    /// Off (default): the query is literal text.
    pub regex: bool,
}

/// A cell in grid coordinates: `line` 0 is the top of the live screen, negative lines are scrollback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GridPoint {
    pub line: i32,
    pub col: u16,
}

/// One match; `start` and `end` are inclusive cells. A match can continue over soft-wrapped lines, never over a hard newline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchMatch {
    pub start: GridPoint,
    pub end: GridPoint,
    /// `None` = match in the live grid (hot ring). `Some(i)` = match in cold tier line `i` (0 = oldest stored).
    pub cold_tier_line: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchResults {
    /// Newest (bottom of the buffer) first, at most [`MAX_MATCHES`].
    pub matches: Vec<SearchMatch>,
    /// More matches exist than were counted.
    pub capped: bool,
}

/// What the find bar shows after a search or a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FindStatus {
    /// 1-based position of the current match, counted from the newest; `None` when there is no match or it lies past the cap.
    pub current: Option<usize>,
    /// Matches counted (≤ [`MAX_MATCHES`]).
    pub total: usize,
    pub capped: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchError {
    Empty,
    TooLong,
    /// The regex doesn't parse, or it is too complex for the DFA size limit.
    InvalidRegex(String),
}

impl fmt::Display for SearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SearchError::Empty => f.write_str("empty query"),
            SearchError::TooLong => write!(f, "query longer than {MAX_QUERY_LEN} bytes"),
            SearchError::InvalidRegex(e) => write!(f, "invalid regex: {e}"),
        }
    }
}

impl std::error::Error for SearchError {}

/// Characters with a meaning in regex syntax (the same set as `regex_syntax::is_meta_character`).
fn is_meta(c: char) -> bool {
    matches!(
        c,
        '\\' | '.'
            | '+'
            | '*'
            | '?'
            | '('
            | ')'
            | '|'
            | '['
            | ']'
            | '{'
            | '}'
            | '^'
            | '$'
            | '#'
            | '&'
            | '-'
            | '~'
    )
}

/// The pattern handed to the DFA. Case handling is always explicit, overriding alacritty's smart-case default.
pub fn build_pattern(query: &str, opts: SearchOptions) -> Result<String, SearchError> {
    if query.is_empty() {
        return Err(SearchError::Empty);
    }
    if query.len() > MAX_QUERY_LEN {
        return Err(SearchError::TooLong);
    }
    let mut p = String::with_capacity(query.len() * 2 + 8);
    p.push_str(if opts.case_sensitive { "(?-i)" } else { "(?i)" });
    if opts.regex {
        // Group so a top-level alternation stays under the flag prefix.
        p.push_str("(?:");
        p.push_str(query);
        p.push(')');
    } else {
        for c in query.chars() {
            if is_meta(c) {
                p.push('\\');
            }
            p.push(c);
        }
    }
    Ok(p)
}

/// Whether a pattern can scan a block of lines joined by `'\n'` with the multiline flag and give the same matches
/// as scanning each line alone. Cross-line and zero-width matches are detected at run time and fall back to
/// per-line scanning; patterns with text anchors (`\A`, `\z`, `\Z`) or an inline `m`/`R`/`-` flag are refused here.
fn joined_scan_safe(query: &str, opts: SearchOptions) -> bool {
    if !opts.regex {
        return !query.contains(['\n', '\r']);
    }
    if query.contains("\\A") || query.contains("\\z") || query.contains("\\Z") {
        return false;
    }
    let bytes = query.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'(' && bytes[i + 1] == b'?' {
            let mut j = i + 2;
            while j < bytes.len() {
                match bytes[j] {
                    b'm' | b'R' | b'-' => return false,
                    b'i' | b's' | b'x' | b'u' | b'U' => j += 1,
                    _ => break,
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    true
}

/// Compiles the hot-grid DFA regex, the per-line cold regex and, when line-safe, the multiline regex used to scan a
/// whole cold block at once.
fn compile(
    query: &str,
    opts: SearchOptions,
) -> Result<(RegexSearch, regex::Regex, Option<regex::Regex>), SearchError> {
    let pattern = build_pattern(query, opts)?;
    let dfa = RegexSearch::new(&pattern).map_err(|e| SearchError::InvalidRegex(e.to_string()))?;
    let plain =
        regex::Regex::new(&pattern).map_err(|e| SearchError::InvalidRegex(e.to_string()))?;
    let joined = if joined_scan_safe(query, opts) {
        let multiline = format!("(?m){pattern}");
        Some(regex::Regex::new(&multiline).map_err(|e| SearchError::InvalidRegex(e.to_string()))?)
    } else {
        None
    };
    Ok((dfa, plain, joined))
}

fn joined_cold_regex(
    pattern: &str,
    query: &str,
    opts: SearchOptions,
) -> Result<Option<regex::Regex>, SearchError> {
    if !joined_scan_safe(query, opts) {
        return Ok(None);
    }
    let multiline = format!("(?m){pattern}");
    regex::Regex::new(&multiline)
        .map(Some)
        .map_err(|e| SearchError::InvalidRegex(e.to_string()))
}

/// For an ASCII plain query, the needle used by the fast literal cold scan (lowercased unless case-sensitive).
/// `None` for regex queries, non-ASCII queries, or queries with line breaks.
fn cold_literal(query: &str, opts: SearchOptions) -> Option<(String, bool)> {
    if opts.regex || !query.is_ascii() || query.is_empty() || query.contains(['\n', '\r']) {
        return None;
    }
    let needle = if opts.case_sensitive {
        query.to_string()
    } else {
        query.to_ascii_lowercase()
    };
    Some((needle, opts.case_sensitive))
}

fn grid_point(p: Point) -> GridPoint {
    GridPoint {
        line: p.line.0,
        col: u16::try_from(p.column.0).unwrap_or(u16::MAX),
    }
}

/// Every match from the bottom of the buffer upwards, newest first, stopping at [`MAX_MATCHES`].
fn scan_newest_first(t: &Term<Listener>, regex: &mut RegexSearch, out: &mut Vec<Match>) -> bool {
    out.clear();
    let top = Point::new(t.topmost_line(), Column(0));
    let mut point = Point::new(t.bottommost_line(), t.last_column());
    while let Some(m) = t.regex_search_left(regex, point, top) {
        if out.len() == MAX_MATCHES {
            return true;
        }
        let start = *m.start();
        if start > point {
            break; // The DFA wrapped around the buffer: no further progress.
        }
        out.push(m);
        if start <= top {
            break;
        }
        // Continue strictly before this match, so matches never overlap or repeat.
        point = t
            .expand_wide(start, Direction::Left)
            .sub(t, Boundary::Grid, 1);
    }
    false
}

/// Matches intersecting `first..=last` lines, oldest first, into `out` (cleared first).
fn scan_lines(
    t: &Term<Listener>,
    regex: &mut RegexSearch,
    first: Line,
    last: Line,
    out: &mut Vec<Match>,
) {
    out.clear();
    let mut point = Point::new(first, Column(0));
    let end = Point::new(last, t.last_column());
    while point <= end {
        let Some(m) = t.regex_search_right(regex, point, end) else {
            break;
        };
        let m_end = *m.end();
        // Guard against the DFA wrapping around the buffer: keep only forward progress.
        if *m.start() < point {
            break;
        }
        out.push(m);
        if m_end >= end || out.len() >= MAX_MATCHES {
            break;
        }
        point = t
            .expand_wide(m_end, Direction::Right)
            .add(t, Boundary::Grid, 1);
    }
}

/// Appends cold-tier matches, newest stored line first, up to `out.len() == limit`. Returns `true` when a further
/// match exists past the limit. A whole block is scanned as one text when the pattern is line-safe (one regex
/// pass per block instead of one per line); a match that crosses a `'\n'` or has zero width falls back to the
/// per-line scan for that block, so the result is the same as scanning each line alone.
fn scan_cold_newest_first(
    ct: Option<&ColdTier>,
    regex: &regex::Regex,
    joined_regex: Option<&regex::Regex>,
    literal: Option<(&str, bool)>,
    out: &mut Vec<SearchMatch>,
    limit: usize,
) -> bool {
    let Some(ct) = ct else { return false };
    let col = |b: usize| u16::try_from(b).unwrap_or(u16::MAX);
    let joined_regex = joined_regex.filter(|_| !regex.is_match(""));
    let mut capped = false;
    ct.for_each_block_rev(|base, lines| {
        if lines.is_empty() {
            return true;
        }
        let mut per_line: Vec<Vec<(usize, usize)>> = vec![Vec::new(); lines.len()];
        let mut line_scan = true;
        if let Some((needle, case_sensitive)) =
            literal.filter(|_| lines.iter().all(|l| l.is_ascii()))
        {
            // ASCII plain query in an ASCII block: byte-exact substring search (the pattern for a plain query is
            // the escaped literal, so this gives the same matches, and a needle without line breaks cannot cross
            // a '\n').
            let mut joined = String::with_capacity(lines.iter().map(|l| l.len() + 1).sum());
            let mut starts = Vec::with_capacity(lines.len());
            for (i, line) in lines.iter().enumerate() {
                starts.push(joined.len());
                joined.push_str(line);
                if i + 1 < lines.len() {
                    joined.push('\n');
                }
            }
            let lowered;
            let hay: &str = if case_sensitive {
                &joined
            } else {
                lowered = joined.to_ascii_lowercase();
                &lowered
            };
            let mut from = 0;
            while from < hay.len() {
                let Some(pos) = hay[from..].find(needle) else {
                    break;
                };
                let start = from + pos;
                let end = start + needle.len();
                let line_i = starts.partition_point(|&s| s <= start).saturating_sub(1);
                let line_start = starts[line_i];
                per_line[line_i].push((start - line_start, end - 1 - line_start));
                from = end;
            }
            line_scan = false;
        } else if let Some(jr) = joined_regex {
            let mut joined = String::with_capacity(lines.iter().map(|l| l.len() + 1).sum());
            let mut starts = Vec::with_capacity(lines.len());
            for (i, line) in lines.iter().enumerate() {
                starts.push(joined.len());
                joined.push_str(line);
                if i + 1 < lines.len() {
                    joined.push('\n');
                }
            }
            let mut crosses = false;
            line_scan = false;
            for m in jr.find_iter(&joined) {
                let (start, end) = (m.start(), m.end());
                if end <= start {
                    crosses = true;
                    break;
                }
                let line_i = starts.partition_point(|&s| s <= start).saturating_sub(1);
                let line_start = starts[line_i];
                if end > line_start + lines[line_i].len() {
                    crosses = true;
                    break;
                }
                per_line[line_i].push((start - line_start, end - 1 - line_start));
            }
            if crosses {
                for v in &mut per_line {
                    v.clear();
                }
                line_scan = true;
            }
        }
        if line_scan {
            for (i, line) in lines.iter().enumerate() {
                for m in regex.find_iter(line) {
                    per_line[i].push((m.start(), m.end().saturating_sub(1)));
                }
            }
        }
        for i in (0..lines.len()).rev() {
            for &(s, e) in &per_line[i] {
                if out.len() >= limit {
                    capped = true;
                    return false;
                }
                out.push(SearchMatch {
                    start: GridPoint {
                        line: 0,
                        col: col(s),
                    },
                    end: GridPoint {
                        line: 0,
                        col: col(e),
                    },
                    cold_tier_line: Some(base + i),
                });
            }
        }
        true
    });
    capped
}

/// Live find state of a session: the compiled query, the current match and per-frame highlight scratch space.
pub(crate) struct Find {
    regex: RegexSearch,
    cold_regex: regex::Regex,
    cold_joined_regex: Option<regex::Regex>,
    cold_literal: Option<(String, bool)>,
    /// Hot (grid) matches, newest first.
    newest_first: Vec<Match>,
    /// Cold-tier matches, newest stored line first; warm with the hot matches up to [`MAX_MATCHES`].
    cold_newest_first: Vec<SearchMatch>,
    pub(crate) current: Option<Match>,
    /// Index into `cold_newest_first` when the current match is in the cold tier (not drawn in the grid).
    current_cold: Option<usize>,
    capped: bool,
    /// Matches near the viewport, oldest first; refilled every snapshot, capacity reused (no steady-state allocation).
    pub(crate) visible: Vec<Match>,
}

/// Recomputes the newest-first hot and cold match lists, respecting [`MAX_MATCHES`] across both.
fn scan_matches(find: &mut Find, t: &Term<Listener>, cold: Option<&ColdTier>) {
    let hot_capped = scan_newest_first(t, &mut find.regex, &mut find.newest_first);
    find.cold_newest_first.clear();
    let cold_capped = if hot_capped {
        false
    } else {
        let remaining = MAX_MATCHES - find.newest_first.len();
        let literal = find
            .cold_literal
            .as_ref()
            .map(|(needle, case_sensitive)| (needle.as_str(), *case_sensitive));
        scan_cold_newest_first(
            cold,
            &find.cold_regex,
            find.cold_joined_regex.as_ref(),
            literal,
            &mut find.cold_newest_first,
            remaining,
        )
    };
    find.capped = hot_capped || cold_capped;
}

impl Find {
    fn status(&self) -> FindStatus {
        let current = if let Some(i) = self.current_cold {
            Some(self.newest_first.len() + i + 1)
        } else {
            self.current
                .as_ref()
                .and_then(|c| self.newest_first.iter().position(|m| m == c))
                .map(|i| i + 1)
        };
        FindStatus {
            current,
            total: self.newest_first.len() + self.cold_newest_first.len(),
            capped: self.capped,
        }
    }

    /// Recomputes the matches near the viewport for highlighting.
    pub(crate) fn refresh_visible(&mut self, t: &Term<Listener>) {
        let offset = i32::try_from(t.grid().display_offset()).unwrap_or(0);
        let rows = i32::try_from(t.screen_lines()).unwrap_or(1);
        let top = Line(-offset - HIGHLIGHT_MARGIN).max(t.topmost_line());
        let bottom = Line(rows - 1 - offset + HIGHLIGHT_MARGIN).min(t.bottommost_line());
        scan_lines(t, &mut self.regex, top, bottom, &mut self.visible);
    }
}

fn scroll_to(t: &mut Term<Listener>, m: &Match) {
    t.scroll_to_point(*m.end());
    t.scroll_to_point(*m.start());
}

impl Session {
    /// All matches of `query` in the scrollback and screen, newest first, capped at [`MAX_MATCHES`].
    /// Read-only: it doesn't change the view or the find state.
    pub fn search(&self, query: &str, opts: SearchOptions) -> Result<SearchResults, SearchError> {
        let pattern = build_pattern(query, opts)?;
        let mut regex =
            RegexSearch::new(&pattern).map_err(|e| SearchError::InvalidRegex(e.to_string()))?;
        let cold_regex =
            regex::Regex::new(&pattern).map_err(|e| SearchError::InvalidRegex(e.to_string()))?;
        let cold_joined_regex = joined_cold_regex(&pattern, query, opts)?;
        let literal = cold_literal(query, opts);
        let literal = literal
            .as_ref()
            .map(|(needle, case_sensitive)| (needle.as_str(), *case_sensitive));

        let t = self.term.lock();
        let mut found: Vec<SearchMatch> = Vec::new();
        let mut raw: Vec<Match> = Vec::new();
        let capped = scan_newest_first(&t, &mut regex, &mut raw);
        for m in raw {
            found.push(SearchMatch {
                start: grid_point(*m.start()),
                end: grid_point(*m.end()),
                cold_tier_line: None,
            });
        }
        drop(t);

        let mut capped = capped;
        // Also search the compressed cold tier (TERM-005 / TERM-006), newest first.
        if !capped {
            let cold_tier = self.cold_tier.lock().unwrap_or_else(|e| e.into_inner());
            if scan_cold_newest_first(
                cold_tier.as_ref(),
                &cold_regex,
                cold_joined_regex.as_ref(),
                literal,
                &mut found,
                MAX_MATCHES,
            ) {
                capped = true;
            }
        }

        Ok(SearchResults {
            matches: found,
            capped,
        })
    }

    /// The text a match covers (soft-wrapped lines joined).
    pub fn match_text(&self, m: &SearchMatch) -> String {
        if let Some(cold_idx) = m.cold_tier_line {
            let line = self.cold_tier_get(cold_idx).unwrap_or_default();
            let start = m.start.col as usize;
            let end = m.end.col as usize + 1;
            return line
                .get(start..end.min(line.len()))
                .unwrap_or(&line)
                .to_string();
        }
        let t = self.term.lock();
        let p = |g: GridPoint| Point::new(Line(g.line), Column(usize::from(g.col)));
        t.bounds_to_string(p(m.start), p(m.end))
    }

    /// Starts or updates the find-bar search: counts matches, makes the one nearest above the bottom of the view current,
    /// scrolls it into view and highlights matches in every later [`Session::snapshot`]. Never resizes the grid.
    pub fn find(&self, query: &str, opts: SearchOptions) -> Result<FindStatus, SearchError> {
        let compiled = compile(query, opts);
        // Lock order everywhere: term, then find.
        let mut t = self.term.lock();
        let mut slot = self.find.lock().unwrap_or_else(|e| e.into_inner());
        let (mut regex, cold_regex, cold_joined_regex) = match compiled {
            Ok(r) => r,
            Err(e) => {
                *slot = None;
                return Err(e);
            }
        };
        self.output_since_find.store(false, Ordering::Relaxed);
        let mut newest_first = Vec::new();
        let hot_capped = scan_newest_first(&t, &mut regex, &mut newest_first);
        let mut cold_newest_first = Vec::new();
        let cold_capped = if hot_capped {
            false
        } else {
            let cold_tier = self.cold_tier.lock().unwrap_or_else(|e| e.into_inner());
            let literal = cold_literal(query, opts);
            let literal = literal
                .as_ref()
                .map(|(needle, case_sensitive)| (needle.as_str(), *case_sensitive));
            scan_cold_newest_first(
                cold_tier.as_ref(),
                &cold_regex,
                cold_joined_regex.as_ref(),
                literal,
                &mut cold_newest_first,
                MAX_MATCHES - newest_first.len(),
            )
        };
        let capped = hot_capped || cold_capped;
        let current = if t.grid().display_offset() == 0 {
            newest_first.first().cloned()
        } else if newest_first.is_empty() {
            None
        } else {
            // Never past the history (see feed::clamp_display_offset).
            let offset = t.grid().display_offset().min(t.grid().history_size());
            let offset = i32::try_from(offset).unwrap_or(0);
            let rows = i32::try_from(t.screen_lines()).unwrap_or(1);
            let view_bottom = Point::new(Line(rows - 1 - offset), t.last_column());
            t.search_next(&mut regex, view_bottom, Direction::Left, Side::Left, None)
        };
        // No hot match: the newest cold-tier match is current (cold lines are not drawn in the grid).
        let current_cold = match (&current, cold_newest_first.is_empty()) {
            (Some(_), _) => None,
            (None, false) => Some(0),
            (None, true) => None,
        };
        if let Some(m) = &current {
            scroll_to(&mut t, m);
        }
        let find = Find {
            regex,
            cold_regex,
            cold_joined_regex,
            cold_literal: cold_literal(query, opts),
            newest_first,
            cold_newest_first,
            current,
            current_cold,
            capped,
            visible: Vec::new(),
        };
        let status = find.status();
        *slot = Some(find);
        Ok(status)
    }

    /// Moves to the next older (`older = true`, Enter) or newer (⇧Enter) match, wrapping around, and scrolls to it.
    /// Hot and cold-tier matches are one newest-first list; moving to a cold-tier match changes the status only
    /// (cold lines are not drawn in the grid, so the view stays where it is). The count is refreshed on every step,
    /// so a resize or new output never leaves a stale match. `None` when no find is active.
    pub fn find_step(&self, older: bool) -> Option<FindStatus> {
        let mut t = self.term.lock();
        let mut slot = self.find.lock().unwrap_or_else(|e| e.into_inner());
        let find = slot.as_mut()?;
        self.output_since_find.store(false, Ordering::Relaxed);
        let cold_tier = self.cold_tier.lock().unwrap_or_else(|e| e.into_inner());
        scan_matches(find, &t, cold_tier.as_ref());
        drop(cold_tier);
        let hot_len = find.newest_first.len();
        let cold_len = find.cold_newest_first.len();
        let total = hot_len + cold_len;
        if total == 0 {
            find.current = None;
            find.current_cold = None;
            return Some(find.status());
        }
        let current = if let Some(i) = find.current_cold {
            (i < cold_len).then_some(hot_len + i)
        } else {
            find.current
                .as_ref()
                .and_then(|c| find.newest_first.iter().position(|m| m == c))
        };
        let next = match current {
            Some(p) if older => (p + 1) % total,
            Some(p) => (p + total - 1) % total,
            None => 0,
        };
        if next < hot_len {
            let m = find.newest_first[next].clone();
            scroll_to(&mut t, &m);
            find.current = Some(m);
            find.current_cold = None;
        } else {
            find.current = None;
            find.current_cold = Some(next - hot_len);
        }
        Some(find.status())
    }

    /// Ends the find-bar search and its highlights. The view stays where it is.
    pub fn find_clear(&self) {
        *self.find.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    pub fn find_active(&self) -> bool {
        self.find
            .lock()
            .map(|f| f.is_some())
            .unwrap_or_else(|e| e.into_inner().is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_queries_are_escaped() {
        let p = build_pattern("a.b*(c)", SearchOptions::default()).expect("pattern");
        assert_eq!(p, r"(?i)a\.b\*\(c\)");
        assert!(RegexSearch::new(&p).is_ok());
    }

    #[test]
    fn every_meta_character_compiles_as_a_literal() {
        let q = r"\.+*?()|[]{}^$#&-~";
        let p = build_pattern(q, SearchOptions::default()).expect("pattern");
        assert!(RegexSearch::new(&p).is_ok(), "{p}");
    }

    #[test]
    fn case_flag_is_explicit() {
        let on = SearchOptions {
            case_sensitive: true,
            regex: false,
        };
        assert!(build_pattern("x", on).expect("p").starts_with("(?-i)"));
        assert!(
            build_pattern("X", SearchOptions::default())
                .expect("p")
                .starts_with("(?i)")
        );
    }

    #[test]
    fn regex_alternation_stays_under_the_flag() {
        let opts = SearchOptions {
            case_sensitive: true,
            regex: true,
        };
        assert_eq!(build_pattern("a|b", opts).expect("p"), "(?-i)(?:a|b)");
    }

    #[test]
    fn empty_and_oversized_queries_are_rejected() {
        let o = SearchOptions::default();
        assert_eq!(build_pattern("", o), Err(SearchError::Empty));
        let long = "x".repeat(MAX_QUERY_LEN + 1);
        assert_eq!(build_pattern(&long, o), Err(SearchError::TooLong));
    }

    /// A stream that never delivers bytes and never ends: the session stays open for the whole test.
    struct Never;
    impl std::io::Read for Never {
        fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
            loop {
                std::thread::park();
            }
        }
    }

    /// A session with hot matches (two, one in scrollback) and two cold-tier matches for "needle".
    fn mixed_session() -> Session {
        use crate::{NoControl, Size, Stream, StreamSpec};
        use std::sync::Arc;
        let spec = StreamSpec {
            connecting: None,
            connect: Box::new(|| {
                Ok(Stream {
                    reader: Box::new(Never),
                    writer: Box::new(std::io::sink()),
                    control: Arc::new(NoControl),
                    banner: None,
                })
            }),
        };
        let size = Size {
            cols: 80,
            rows: 24,
            cell_width: 8,
            cell_height: 16,
        };
        let mut prelude = String::from("hot needle old\r\n");
        for i in 0..30 {
            prelude.push_str(&format!("filler {i}\r\n"));
        }
        prelude.push_str("hot needle new\r\n");
        let mut s =
            Session::spawn_stream_seeded(spec, size, prelude.as_bytes(), |_| {}).expect("spawn");
        s.set_scrollback_cap(Some(64 * 1024));
        s.record_scrollback_text("cold needle old\ncold needle newer\n");
        s
    }

    const PLAIN: SearchOptions = SearchOptions {
        case_sensitive: false,
        regex: false,
    };

    /// Mixed hot+cold: the count covers both tiers (newest hot first, then newest cold), stepping moves through
    /// both, only a hot match scrolls the grid, and the list wraps in both directions.
    #[test]
    fn find_counts_and_steps_through_hot_and_cold_matches() {
        let s = mixed_session();
        let st = s.find("needle", PLAIN).expect("find");
        assert_eq!((st.current, st.total, st.capped), (Some(1), 4, false));
        let st = s.find_step(true).expect("active");
        assert_eq!(st.current, Some(2));
        let hot_offset = s.snapshot(&crate::Palette::default()).display_offset;
        assert!(hot_offset > 0, "a hot scrollback match scrolls the grid");
        let st = s.find_step(true).expect("active");
        assert_eq!(st.current, Some(3), "first cold-tier match");
        let cold_offset = s.snapshot(&crate::Palette::default()).display_offset;
        assert_eq!(
            cold_offset, hot_offset,
            "a cold-tier match does not scroll the grid"
        );
        let st = s.find_step(true).expect("active");
        assert_eq!(st.current, Some(4), "second cold-tier match");
        assert_eq!(
            s.snapshot(&crate::Palette::default()).display_offset,
            hot_offset
        );
        let st = s.find_step(true).expect("active");
        assert_eq!(st.current, Some(1), "wraps to the newest hot match");
        let st = s.find_step(false).expect("active");
        assert_eq!(
            st.current,
            Some(4),
            "⇧Enter wraps back to the oldest cold match"
        );
        let r = s.search("needle", PLAIN).expect("search");
        assert_eq!(r.matches.len(), 4);
        assert_eq!(
            r.matches
                .iter()
                .filter(|m| m.cold_tier_line.is_some())
                .count(),
            2
        );
        s.find_clear();
        assert!(!s.find_active());
    }

    /// Cold-only matches: the newest cold match is current and the grid stays at the bottom. Past [`MAX_MATCHES`]
    /// the combined count caps at 1000 and reports capped, and stepping keeps moving within the cap.
    #[test]
    fn find_cold_only_and_cap_across_tiers() {
        let s = mixed_session();
        let st = s.find("cold needle", PLAIN).expect("find");
        assert_eq!((st.current, st.total, st.capped), (Some(1), 2, false));
        assert_eq!(
            s.snapshot(&crate::Palette::default()).display_offset,
            0,
            "cold matches never scroll the grid"
        );
        assert_eq!(s.find_step(true).expect("active").current, Some(2));

        s.record_scrollback_text(&"x ".repeat(1200));
        let st = s.find("x", PLAIN).expect("find");
        assert_eq!(
            (st.current, st.total, st.capped),
            (Some(1), MAX_MATCHES, true)
        );
        let r = s.search("x", PLAIN).expect("search");
        assert!(r.capped);
        assert_eq!(r.matches.len(), MAX_MATCHES);
        let st = s.find_step(true).expect("active");
        assert_eq!((st.current, st.total), (Some(2), MAX_MATCHES));
        s.find_clear();
    }
}
