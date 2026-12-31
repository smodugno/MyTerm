//! The session's own path from output bytes to the grid: [`OscFilter`] → vte → `Term`, with OSC 133 marks recorded at
//! their exact byte position (TERM-008, TERM-010). Used by stream sessions (SSH, telnet, serial) on their reader
//! thread and by local PTY sessions on Unix inside the PTY tap (`MyTerm-pty-tap`), so both get the same filtering.
//!
//! Hot path: no allocation per byte or per chunk; plain text costs one `memchr` in the filter on top of vte.

use crate::cold_tier::ColdTier;
use crate::links::LinkTable;
use crate::marks::Marks;
use crate::osc_filter::{FilterStats, Mark, OscFilter, Sink};
use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::term::Term;
use alacritty_terminal::vte::ansi::{Processor, StdSyncHandler};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};

/// ENQ (0x05): the server asks the terminal to identify itself; the terminal answers with its answerback string.
const ENQ: u8 = 0x05;

/// How many history lines the cold-tier capture keeps as an overlap window to count new scrollback lines.
const COLD_CAPTURE_TAIL: usize = 32;
/// Cold-tier capture feeds a chunk in parts of at most this many lines / bytes, so a part never scrolls lines past
/// the fixed hot ring before the capture sees them.
const FEED_PART_MAX_LINES: usize = 512;
const FEED_PART_MAX_BYTES: usize = 16 * 1024;

/// Shared answerback configuration (TERM-016 acceptance 3): the [`crate::Session`] sets the string and where it goes,
/// the [`Feeder`] on the session's I/O thread calls the sink for every ENQ (0x05) it receives. Cloned handles share
/// one state, so the setting can change while the session runs.
#[derive(Clone, Default)]
pub struct Answerback {
    inner: Arc<Mutex<AnswerbackState>>,
}

/// Writes the answerback bytes back to the peer.
type AnswerSink = Arc<dyn Fn(&[u8]) + Send + Sync>;

#[derive(Default)]
struct AnswerbackState {
    text: Option<String>,
    /// Writes the answerback bytes back to the peer. `None` disables answering even when `text` is set.
    sink: Option<AnswerSink>,
}

impl Answerback {
    /// Sets the answerback string; `None` disables answering.
    pub fn set(&self, text: Option<String>) {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).text = text;
    }

    /// Sets where the answerback goes; `None` disables answering even when a string is set.
    pub fn set_sink(&self, sink: Option<AnswerSink>) {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).sink = sink;
    }

    /// Answers `count` ENQs with the configured string, if a string and a sink are set.
    fn answer(&self, count: usize) {
        if count == 0 {
            return;
        }
        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let (Some(text), Some(sink)) = (guard.text.as_ref(), guard.sink.as_ref()) else {
            return;
        };
        let bytes = text.as_bytes();
        for _ in 0..count {
            sink(bytes);
        }
    }
}

/// Incoming single-byte charsets (TERM-016 acceptance 4). The default decodes ISO-8859-1 for bytes that are not
/// valid UTF-8 and lets valid UTF-8 through unchanged, so modern UTF-8 output still renders.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Charset {
    #[default]
    Iso8859_1,
    Cp437,
    Cp1252,
    /// Bytes go to the VT parser unchanged (UTF-8 as the engine decodes it; internal, for raw-byte paths).
    Utf8,
}

impl Charset {
    fn code(self) -> u8 {
        match self {
            Charset::Iso8859_1 => 0,
            Charset::Cp437 => 1,
            Charset::Cp1252 => 2,
            Charset::Utf8 => 3,
        }
    }

    fn from_code(code: u8) -> Charset {
        match code {
            1 => Charset::Cp437,
            2 => Charset::Cp1252,
            3 => Charset::Utf8,
            _ => Charset::Iso8859_1,
        }
    }
}

/// Shared incoming charset (TERM-016 acceptance 4), set by the [`crate::Session`] and read on the [`Feeder`]'s thread.
#[derive(Clone, Default)]
pub struct CharsetSlot {
    code: Arc<AtomicU8>,
}

impl CharsetSlot {
    pub fn set(&self, charset: Charset) {
        self.code.store(charset.code(), Ordering::Release);
    }

    pub fn get(&self) -> Charset {
        Charset::from_code(self.code.load(Ordering::Acquire))
    }
}

/// Bytes of an incomplete UTF-8 sequence held back until the next chunk (ISO-8859-1 auto mode).
#[derive(Default)]
struct PendingUtf8 {
    buf: [u8; 4],
    len: usize,
}

impl PendingUtf8 {
    fn set(&mut self, tail: &[u8]) {
        let n = tail.len().min(self.buf.len());
        self.buf[..n].copy_from_slice(&tail[tail.len() - n..]);
        self.len = n;
    }
}

/// Maps every byte >= 0x80 from a single-byte charset to its Unicode character (encoded as UTF-8). `None` when the
/// chunk is pure ASCII (no allocation, no copy).
fn transcode_high(bytes: &[u8], charset: Charset) -> Option<Vec<u8>> {
    if bytes.is_ascii() {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() + bytes.len() / 2);
    for &b in bytes {
        if b < 0x80 {
            out.push(b);
            continue;
        }
        let ch = match charset {
            Charset::Cp437 => cp437_char(b),
            Charset::Cp1252 => cp1252_char(b),
            Charset::Iso8859_1 | Charset::Utf8 => char::from(b),
        };
        let mut buf = [0u8; 4];
        out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
    }
    Some(out)
}

/// Decodes bytes as UTF-8 where valid and as ISO-8859-1 for invalid bytes, holding back an incomplete trailing
/// UTF-8 sequence in `pending`.
fn decode_latin1_auto(out: &mut Vec<u8>, bytes: &[u8], pending: &mut PendingUtf8) {
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] < 0x80 {
            out.push(bytes[i]);
            i += 1;
            continue;
        }
        match std::str::from_utf8(&bytes[i..]) {
            Ok(s) => {
                out.extend_from_slice(s.as_bytes());
                return;
            }
            Err(e) => {
                let valid = e.valid_up_to();
                if valid > 0 {
                    out.extend_from_slice(&bytes[i..i + valid]);
                    i += valid;
                }
                if i >= bytes.len() {
                    return;
                }
                match e.error_len() {
                    None => {
                        pending.set(&bytes[i..]);
                        return;
                    }
                    Some(n) => {
                        for &b in &bytes[i..i + n] {
                            let mut buf = [0u8; 4];
                            out.extend_from_slice(char::from(b).encode_utf8(&mut buf).as_bytes());
                        }
                        i += n;
                    }
                }
            }
        }
    }
}

/// CP437 glyph for byte 0x80..=0xFF.
fn cp437_char(b: u8) -> char {
    const TABLE: [char; 128] = [
        'Ç', 'ü', 'é', 'â', 'ä', 'à', 'å', 'ç', 'ê', 'ë', 'è', 'ï', 'î', 'ì', 'Ä', 'Å', 'É', 'æ',
        'Æ', 'ô', 'ö', 'ò', 'û', 'ù', 'ÿ', 'Ö', 'Ü', '¢', '£', '¥', '₧', 'ƒ', 'á', 'í', 'ó', 'ú',
        'ñ', 'Ñ', 'ª', 'º', '¿', '⌐', '¬', '½', '¼', '¡', '«', '»', '░', '▒', '▓', '│', '┤', '╡',
        '╢', '╖', '╕', '╣', '║', '╗', '╝', '╜', '╛', '┐', '└', '┴', '┬', '├', '─', '┼', '╞', '╟',
        '╚', '╔', '╩', '╦', '╠', '═', '╬', '╧', '╨', '╤', '╥', '╙', '╘', '╒', '╓', '╫', '╪', '┘',
        '┌', '█', '▄', '▌', '▐', '▀', 'α', 'ß', 'Γ', 'π', 'Σ', 'σ', 'µ', 'τ', 'Φ', 'Θ', 'Ω', 'δ',
        '∞', 'φ', 'ε', '∩', '≡', '±', '≥', '≤', '⌠', '⌡', '÷', '≈', '°', '∙', '·', '√', 'ⁿ', '²',
        '■', '\u{a0}',
    ];
    TABLE[usize::from(b - 0x80)]
}

/// CP1252 glyph for byte 0x80..=0xFF (undefined 0x81, 0x8D, 0x8F, 0x90, 0x9D map to their C1 control).
fn cp1252_char(b: u8) -> char {
    const HIGH: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž',
        '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}',
        'ž', 'Ÿ',
    ];
    if b < 0xa0 {
        HIGH[usize::from(b - 0x80)]
    } else {
        char::from(b)
    }
}

pub struct Feeder {
    parser: Processor<StdSyncHandler>,
    filter: OscFilter,
    marks: Marks,
    links: Arc<LinkTable>,
    /// Compressed cold tier (TERM-005): new scrollback lines are captured into it as they scroll into the hot
    /// ring, so the cold tier stays in step with live output without manual recording. `None` when disabled.
    cold_tier: Option<Arc<Mutex<Option<ColdTier>>>>,
    /// History line count at the last capture.
    last_hist: usize,
    /// The last up to `COLD_CAPTURE_TAIL` history lines (oldest first) at the last capture: an overlap window that
    /// finds how many new lines entered the hot ring during a part, also when the ring is full and wrapped many
    /// lines in one part (the old bottom line moved up by exactly that count).
    tail: Vec<String>,
    /// Answerback on ENQ (TERM-016 acceptance 3), shared with the [`crate::Session`].
    answerback: Answerback,
    /// Incoming charset (TERM-016 acceptance 4), shared with the [`crate::Session`].
    charset: CharsetSlot,
    /// Held-back tail of an incomplete UTF-8 sequence (ISO-8859-1 auto mode).
    pending_utf8: PendingUtf8,
}
use std::time::Instant;

struct FeedSink<'a, T: EventListener> {
    parser: &'a mut Processor<StdSyncHandler>,
    term: &'a mut Term<T>,
    marks: &'a mut Marks,
    links: &'a LinkTable,
}

impl<T: EventListener> Sink for FeedSink<'_, T> {
    #[inline]
    fn bytes(&mut self, bytes: &[u8]) {
        self.parser.advance(self.term, bytes);
    }

    fn mark(&mut self, mark: Mark) {
        // Inside a synchronized update vte hasn't applied the buffered bytes yet: the cursor would be stale (M3).
        if self.parser.sync_bytes_count() > 0 {
            self.parser.stop_sync(self.term);
        }
        self.marks.on_mark(self.term, mark);
    }

    fn link(&mut self, id: Option<&str>, uri: &str) -> u64 {
        self.links.insert(id, uri)
    }
}

impl Feeder {
    pub fn new(links: Arc<LinkTable>) -> Feeder {
        Feeder::with_cold_tier(links, None)
    }

    /// A feeder that also captures new scrollback lines into `cold_tier` as they scroll into the hot ring
    /// (TERM-005 feed-path auto-capture). `None` captures nothing.
    pub fn with_cold_tier(
        links: Arc<LinkTable>,
        cold_tier: Option<Arc<Mutex<Option<ColdTier>>>>,
    ) -> Feeder {
        Feeder {
            parser: Processor::new(),
            filter: OscFilter::new(),
            marks: Marks::default(),
            links,
            cold_tier,
            last_hist: 0,
            tail: Vec::new(),
            answerback: Answerback::default(),
            charset: CharsetSlot::default(),
            pending_utf8: PendingUtf8::default(),
        }
    }

    /// Shares an answerback configuration with the session that owns this feeder (TERM-016 acceptance 3).
    pub fn share_answerback(&mut self, answerback: Answerback) {
        self.answerback = answerback;
    }

    /// Shares an incoming charset with the session that owns this feeder (TERM-016 acceptance 4).
    pub fn share_charset(&mut self, charset: CharsetSlot) {
        self.charset = charset;
    }

    /// Converts `bytes` from the configured charset to UTF-8 (TERM-016 acceptance 4). `None` means `bytes` can be
    /// fed as they are: pure ASCII, or valid UTF-8 under the default ISO-8859-1 auto mode.
    fn prepare(&mut self, bytes: &[u8]) -> Option<Vec<u8>> {
        let charset = self.charset.get();
        if charset == Charset::Utf8 {
            return None;
        }
        if charset != Charset::Iso8859_1 {
            return transcode_high(bytes, charset);
        }
        if self.pending_utf8.len == 0 {
            if bytes.is_ascii() {
                return None;
            }
            match std::str::from_utf8(bytes) {
                Ok(_) => return None,
                Err(e) if e.error_len().is_none() => {
                    let valid = e.valid_up_to();
                    self.pending_utf8.set(&bytes[valid..]);
                    return Some(bytes[..valid].to_vec());
                }
                Err(_) => {}
            }
        }
        let mut input = Vec::with_capacity(self.pending_utf8.len + bytes.len());
        input.extend_from_slice(&self.pending_utf8.buf[..self.pending_utf8.len]);
        input.extend_from_slice(bytes);
        self.pending_utf8.len = 0;
        let mut out = Vec::with_capacity(input.len());
        decode_latin1_auto(&mut out, &input, &mut self.pending_utf8);
        Some(out)
    }

    /// Filters and parses `bytes` into `term`.
    pub fn feed<T: EventListener>(&mut self, term: &mut Term<T>, bytes: &[u8]) {
        let mapped = self.prepare(bytes);
        let bytes: &[u8] = mapped.as_deref().unwrap_or(bytes);
        // TERM-016 acceptance 3: if answerback is configured and the peer sends ENQ (0x05), answer back at once.
        // Scan the raw chunk before filtering: ENQ is a control byte, never part of an OSC or other sequence. The
        // caller passes bytes already stripped of in-band transfer data (XFER-101).
        let enq = bytes.iter().filter(|&&b| b == ENQ).count();
        if enq > 0 {
            self.answerback.answer(enq);
        }
        self.marks.begin_chunk(term, bytes.len());
        let cols = term.columns().max(1);
        if self.cold_tier_active() {
            // Feed in bounded parts. A part scrolls at most a few hundred rows, so every line that entered the hot
            // ring is still there when `capture_cold_tier` runs; one huge chunk would scroll lines past the fixed
            // 10k-line ring before the capture saw them.
            let mut start = 0;
            while start < bytes.len() {
                let mut end = start;
                let mut lf = 0;
                while end < bytes.len() && end - start < FEED_PART_MAX_BYTES {
                    let b = bytes[end];
                    end += 1;
                    if b == b'\n' {
                        lf += 1;
                        if lf >= FEED_PART_MAX_LINES {
                            break;
                        }
                    }
                }
                let part = &bytes[start..end];
                {
                    let mut sink = FeedSink {
                        parser: &mut self.parser,
                        term,
                        marks: &mut self.marks,
                        links: &self.links,
                    };
                    self.filter.feed(part, &mut sink);
                }
                drop_blank_history(term);
                self.capture_cold_tier(term, lf, part.len(), cols);
                start = end;
            }
        } else {
            {
                let mut sink = FeedSink {
                    parser: &mut self.parser,
                    term,
                    marks: &mut self.marks,
                    links: &self.links,
                };
                self.filter.feed(bytes, &mut sink);
            }
            let lf = bytes.iter().filter(|&&b| b == b'\n').count();
            self.capture_cold_tier(term, lf, bytes.len(), cols);
        }
        if self.parser.sync_bytes_count() == 0 {
            self.marks.end_chunk(term);
        }
        clamp_display_offset(term);
        drop_blank_history(term);
    }

    /// Whether a cold tier is currently configured (the shared slot can be filled or emptied by
    /// `Session::set_scrollback_cap` at any time).
    fn cold_tier_active(&self) -> bool {
        self.cold_tier
            .as_ref()
            .is_some_and(|c| c.lock().unwrap_or_else(|e| e.into_inner()).is_some())
    }

    /// Captures newly scrolled-back lines into the cold tier (TERM-005 feed-path auto-capture). The new lines are
    /// the newest `m` history lines (`Line(-m)..Line(-1)`, oldest of the new first), where `m` is how many lines
    /// entered the ring during this part: it is found by locating the previous history tail (an overlap window)
    /// shifted up by `m` lines, so a full ring that wrapped many lines in one part still gives every new line.
    /// `lf` and `bytes` bound the rows a part can have scrolled. No cold tier configured: no-op. Allocates only for
    /// the new lines and the small tail window.
    fn capture_cold_tier<T: EventListener>(
        &mut self,
        term: &mut Term<T>,
        lf: usize,
        bytes: usize,
        cols: usize,
    ) {
        let Some(cold) = self.cold_tier.clone() else {
            return;
        };
        let hist = term.grid().history_size();
        let old_hist = self.last_hist;
        let tail_len = self.tail.len();
        let new_lines: Vec<String> = if hist == 0 || tail_len == 0 {
            if old_hist == 0 && hist > 0 {
                let mut lines = Vec::with_capacity(hist);
                for k in (1..=hist).rev() {
                    lines.push(row_text(term, -(k as i32), cols));
                }
                lines
            } else {
                Vec::new()
            }
        } else if hist < old_hist {
            // History shrank (shrink-resize or clear): resync the tracker, capture nothing new by size.
            Vec::new()
        } else {
            // Rows scrolled by this part: at most one per newline plus wrapped rows.
            let bound = lf.saturating_add(bytes / cols).saturating_add(1);
            let max_m = hist.saturating_sub(tail_len).min(bound);
            let old_bottom = &self.tail[tail_len - 1];
            let mut candidates: Vec<usize> = Vec::new();
            for m in 0..=max_m {
                if row_text(term, -((m + 1) as i32), cols) != *old_bottom {
                    continue;
                }
                let mut ok = true;
                for (i, expected) in self.tail.iter().enumerate().take(tail_len - 1) {
                    let idx = -((m + tail_len - i) as i32);
                    if row_text(term, idx, cols) != *expected {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    candidates.push(m);
                }
            }
            let m = if candidates.is_empty() {
                // The old tail was evicted (a part larger than the ring): best effort from the size growth.
                hist.saturating_sub(old_hist)
            } else if candidates.len() == 1 {
                candidates[0]
            } else {
                // Identical repeated lines can match at several shifts: the newline count (rows scrolled by line
                // feeds) picks the right one for plain lines.
                *candidates
                    .iter()
                    .min_by_key(|&&m| (m as i64 - lf as i64).unsigned_abs())
                    .unwrap()
            };
            let n = m.min(hist);
            let mut lines = Vec::with_capacity(n);
            for k in (1..=n).rev() {
                lines.push(row_text(term, -(k as i32), cols));
            }
            lines
        };
        self.last_hist = hist;
        let keep = hist.min(COLD_CAPTURE_TAIL);
        self.tail.clear();
        self.tail.reserve(keep);
        for k in (1..=keep).rev() {
            self.tail.push(row_text(term, -(k as i32), cols));
        }
        if new_lines.is_empty() {
            return;
        }
        let mut tier = match cold.lock() {
            Ok(t) => t,
            Err(e) => e.into_inner(),
        };
        if let Some(tier) = tier.as_mut() {
            tier.push(new_lines);
        }
    }

    /// Forgets a half-received OSC (before MyTerm writes its own status line into the stream).
    pub fn reset_filter(&mut self) {
        self.filter.reset();
    }

    /// Parses bytes MyTerm itself wrote (status lines), bypassing the filter.
    pub fn advance_raw<T: EventListener>(&mut self, term: &mut Term<T>, bytes: &[u8]) {
        self.parser.advance(term, bytes);
        clamp_display_offset(term);
    }

    /// Bytes held back by an open synchronized update (DEC 2026).
    pub fn sync_bytes_count(&self) -> usize {
        self.parser.sync_bytes_count()
    }

    /// When an open synchronized update must be flushed, if one is open.
    pub fn sync_deadline(&self) -> Option<Instant> {
        self.parser.sync_timeout().sync_timeout()
    }

    /// Applies a synchronized update whose deadline has passed (or `now`, if `force`). Returns whether it flushed.
    pub fn flush_sync<T: EventListener>(&mut self, term: &mut Term<T>, force: bool) -> bool {
        match self.sync_deadline() {
            Some(d) if force || Instant::now() >= d => {
                self.parser.stop_sync(term);
                self.marks.begin_chunk(term, 0);
                self.marks.end_chunk(term);
                clamp_display_offset(term);
                true
            }
            _ => false,
        }
    }

    pub fn stats(&self) -> FilterStats {
        self.filter.stats
    }
}

/// alacritty 0.26 lets the display offset grow past the scrollback: while the view is scrolled back, a scroll region
/// that doesn't start at the top row scrolling up (`ESC[10;20r` then `ESC[S` or line feeds at its bottom) adds to the
/// offset without adding history (`Grid::scroll_up`). Indexing the view then panics, so remote output could crash a
/// frame. Scrolling by 0 clamps the offset to the history (and damages the screen when it moves).
pub(crate) fn clamp_display_offset<T: EventListener>(term: &mut Term<T>) {
    let grid = term.grid();
    if grid.display_offset() > grid.history_size() {
        term.scroll_display(alacritty_terminal::grid::Scroll::Delta(0));
    }
}

/// alacritty 0.26 puts blank rows into the scrollback that no output wrote (issue #175, QA W-S-1):
/// - ED 2 (`CSI 2J`) on a blank screen with no history scrolls one blank row up: its scan for the last written cell
///   stops at row 0 and counts it. ConPTY starts every Windows session with `CSI 2J`, so each fresh tab had a
///   one-row history (and a scrollbar).
/// - A shrink-resize keeps the cursor in view by scrolling the rows above it into history, written or not.
///
/// A history of at most one screen of blank rows holds nothing any program wrote, so it is dropped (as xterm, which
/// saves nothing on ED 2, and Windows Terminal, which saves only written rows, would have none). A longer history is
/// real output and is never examined (O(1)); a short one is scanned newest row first and the scan stops at the first
/// written cell. No allocation. Returns whether anything was dropped.
pub(crate) fn drop_blank_history<T: EventListener>(term: &mut Term<T>) -> bool {
    use alacritty_terminal::grid::GridCell;
    use alacritty_terminal::index::{Column, Line};
    let grid = term.grid();
    let history = grid.history_size();
    if history == 0 || history > grid.screen_lines() {
        return false;
    }
    let cols = grid.columns();
    for i in 1..=history {
        let row = &grid[Line(-(i as i32))];
        if (0..cols).any(|c| !row[Column(c)].is_empty()) {
            return false;
        }
    }
    let gone = Line(-(history as i32))..Line(0);
    if term
        .selection
        .as_ref()
        .is_some_and(|s| s.intersects_range(gone))
    {
        term.selection = None;
    }
    term.grid_mut().clear_history();
    true
}

/// The text of grid row `line` (negative = history; `Line(-1)` is just above the screen), trailing blanks trimmed.
/// `line` outside the grid (e.g. after a shrink) yields an empty string.
fn row_text<T: EventListener>(term: &Term<T>, line: i32, cols: usize) -> String {
    use alacritty_terminal::index::{Column, Line};
    if line < -i32::try_from(term.grid().history_size()).unwrap_or(0) || line >= 0 {
        return String::new();
    }
    let row = &term.grid()[Line(line)];
    let mut s: String = (0..cols).map(|c| row[Column(c)].c).collect();
    while s.ends_with(' ') || s.ends_with('\t') || s.ends_with('\r') {
        s.pop();
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Size;
    use crate::links;
    use crate::marks::{self, ExitStatus, RowMark};
    use crate::osc_filter::valid_uri;
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::index::{Column, Line, Point};
    use alacritty_terminal::term::Config;

    fn term(cols: u16, rows: u16, history: usize) -> Term<VoidListener> {
        let size = Size {
            cols,
            rows,
            cell_width: 8,
            cell_height: 16,
        };
        Term::new(
            Config {
                scrolling_history: history,
                ..Config::default()
            },
            &size,
            VoidListener,
        )
    }

    fn feeder() -> Feeder {
        Feeder::new(Arc::new(LinkTable::new()))
    }

    fn top(t: &Term<VoidListener>) -> i32 {
        -i32::try_from(t.grid().history_size()).unwrap()
    }

    fn text(t: &Term<VoidListener>, line: i32) -> String {
        let row = &t.grid()[Line(line)];
        let s: String = (0..t.columns()).map(|c| row[Column(c)].c).collect();
        s.trim_end().to_string()
    }

    fn mark(t: &Term<VoidListener>, line: i32) -> RowMark {
        marks::cell_mark(&t.grid()[Line(line)][Column(0)])
    }

    fn prompt_rows(t: &Term<VoidListener>) -> Vec<(i32, String, Option<ExitStatus>)> {
        (top(t)..t.screen_lines() as i32)
            .filter(|&l| mark(t, l).prompt)
            .map(|l| (l, text(t, l), mark(t, l).exit))
            .collect()
    }

    /// bash: PS1 carries A and B, PS0 carries C, PROMPT_COMMAND sends D.
    fn bash_cmd(cmd: &str, out: &str, rc: i32) -> String {
        format!("\x1b]133;A\x07$ \x1b]133;B\x07{cmd}\r\n\x1b]133;C\x07{out}\x1b]133;D;{rc}\x07")
    }

    #[test]
    fn a_scroll_region_scrolling_while_scrolled_back_never_leaves_the_view_past_the_history() {
        use alacritty_terminal::grid::Scroll;
        let mut t = term(20, 10, 100);
        let mut f = feeder();
        f.feed(&mut t, "line\r\n".repeat(14).as_bytes());
        t.scroll_display(Scroll::Top);
        let history = t.grid().history_size();
        assert_eq!(t.grid().display_offset(), history);
        // Upstream behaviour (alacritty 0.26), parsed without the feeder: region rows 3..10 scrolled up 5 times
        // adds 5 to the offset but no history, and reading the view would then index outside the grid.
        let mut raw = term(20, 10, 100);
        let mut p: Processor<StdSyncHandler> = Processor::new();
        p.advance(&mut raw, "line\r\n".repeat(14).as_bytes());
        raw.scroll_display(Scroll::Top);
        p.advance(&mut raw, b"\x1b[3;10r\x1b[5S\x1b[r");
        assert!(
            raw.grid().display_offset() > raw.grid().history_size(),
            "alacritty no longer lets the offset pass the history: clamp_display_offset may be unneeded"
        );
        // Through the feeder it is clamped.
        f.feed(&mut t, b"\x1b[3;10r\x1b[5S\x1b[r");
        assert!(t.grid().display_offset() <= t.grid().history_size());
        // The whole view can be read.
        let offset = t.grid().display_offset() as i32;
        for row in 0..10 {
            let _ = &t.grid()[Line(row - offset)];
        }
    }

    #[test]
    fn bash_style_marks_land_on_prompt_rows_with_exit_codes() {
        let mut t = term(40, 10, 1000);
        let mut f = feeder();
        let mut s = String::new();
        s += &bash_cmd("ls", "a\r\nb\r\n", 0);
        s += &bash_cmd("false", "", 1);
        s += &bash_cmd("grep x y", "grep: y: No such file\r\n", 2);
        s += "\x1b]133;A\x07$ \x1b]133;B\x07";
        f.feed(&mut t, s.as_bytes());
        let p = prompt_rows(&t);
        let rows: Vec<_> = p.iter().map(|r| r.1.clone()).collect();
        assert_eq!(rows, ["$ ls", "$ false", "$ grep x y", "$"]);
        let exits: Vec<_> = p.iter().map(|r| r.2).collect();
        assert_eq!(
            exits,
            [
                Some(ExitStatus::Code(0)),
                Some(ExitStatus::Code(1)),
                Some(ExitStatus::Code(2)),
                None
            ]
        );
        assert_eq!(
            marks::last_output(&t).as_deref(),
            Some("grep: y: No such file")
        );
    }

    #[test]
    fn zsh_style_prompt_sp_and_fish_style_two_line_prompts() {
        // zsh: PROMPT_SP draws a reverse "%" and spaces, then CR, before the prompt; D comes from precmd.
        let mut t = term(30, 12, 1000);
        let mut f = feeder();
        let sp = format!("\x1b[7m%\x1b[27m{}\r \r", " ".repeat(29));
        let s = format!(
            "{sp}\x1b]133;A\x07host% \x1b]133;B\x07echo hi\r\n\x1b]133;C\x07hi\r\n\x1b]133;D;0\x07{sp}\x1b]133;A\x07host% \x1b]133;B\x07"
        );
        f.feed(&mut t, s.as_bytes());
        let rows: Vec<_> = prompt_rows(&t).into_iter().map(|r| r.1).collect();
        assert_eq!(rows, ["host% echo hi", "host%"]);
        // fish: a two-line prompt (path, then "> "), no B mark, C with options, D in postexec.
        let mut t = term(30, 12, 1000);
        let mut f = feeder();
        let s = "\x1b]133;A;click_events=1\x07~/src\r\n> make\r\n\x1b]133;C;cmdline_url=make\x07built\r\n\x1b]133;D;0\x07\x1b]133;A;click_events=1\x07~/src\r\n> ";
        f.feed(&mut t, s.as_bytes());
        let rows: Vec<_> = prompt_rows(&t).into_iter().map(|r| r.1).collect();
        assert_eq!(rows, ["~/src", "~/src"], "A marks the first prompt line");
        assert_eq!(marks::last_output(&t).as_deref(), Some("built"));
    }

    #[test]
    fn a_wrapped_prompt_at_the_bottom_still_marks_its_first_row() {
        // S2: 20 columns, a prompt longer than the width, printed on the last row so it scrolls while printing.
        let mut t = term(20, 4, 100);
        let mut f = feeder();
        f.feed(&mut t, b"1\r\n2\r\n3\r\n");
        let prompt = format!(
            "\x1b]133;A\x07{}\r\n$ \x1b]133;B\x07",
            "/very/long/path/".repeat(3)
        );
        f.feed(&mut t, prompt.as_bytes());
        let p = prompt_rows(&t);
        assert_eq!(p.len(), 1);
        assert!(p[0].1.starts_with("/very/long/path/"), "{p:?}");
        // The prompt arriving one byte at a time gives the same row.
        let mut t2 = term(20, 4, 100);
        let mut f2 = feeder();
        f2.feed(&mut t2, b"1\r\n2\r\n3\r\n");
        for b in prompt.as_bytes() {
            f2.feed(&mut t2, std::slice::from_ref(b));
        }
        assert_eq!(prompt_rows(&t2), p);
    }

    #[test]
    fn the_first_prompt_of_a_fresh_terminal_is_marked() {
        let mut t = term(20, 3, 100);
        let mut f = feeder();
        f.feed(
            &mut t,
            b"\x1b]133;A\x07line1\r\nline2\r\nline3\r\nline4\r\n$ \x1b]133;B\x07",
        );
        let p = prompt_rows(&t);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].1, "line1", "tracked through scrolling");
    }

    #[test]
    fn marks_inside_a_synchronized_update_use_the_applied_cursor() {
        // M3: BSU, output, prompt with marks, ESU.
        let mut t = term(30, 8, 100);
        let mut f = feeder();
        let s = "\x1b[?2026hout1\r\nout2\r\n\x1b]133;A\x07$ \x1b]133;B\x07\x1b[?2026l";
        f.feed(&mut t, s.as_bytes());
        let rows: Vec<_> = prompt_rows(&t).into_iter().map(|r| r.1).collect();
        assert_eq!(rows, ["$"]);
        assert_eq!(text(&t, 2), "$");
    }

    #[test]
    fn last_d_wins_and_d_without_a_prompt_does_nothing() {
        let mut t = term(30, 8, 100);
        let mut f = feeder();
        // Command output that prints a fake D;0 before the shell's real D;1.
        let s = "\x1b]133;A\x07$ \x1b]133;B\x07cat x\r\n\x1b]133;C\x07\x1b]133;D;0\x07\x1b]133;D;1\x07\x1b]133;A\x07$ ";
        f.feed(&mut t, s.as_bytes());
        assert_eq!(prompt_rows(&t)[0].2, Some(ExitStatus::Code(1)));
        // A flood of bare D marks with no prompt: no marks, and bounded work.
        let mut t = term(80, 24, 10_000);
        let mut f = feeder();
        let flood = "\x1b]133;D;1\x07".repeat(6000);
        let start = std::time::Instant::now();
        for _ in 0..20 {
            f.feed(&mut t, flood.as_bytes());
        }
        assert!(prompt_rows(&t).is_empty());
        assert!(start.elapsed() < std::time::Duration::from_secs(5));
        // Out-of-range exit codes are "non-zero, other".
        let mut t = term(30, 8, 100);
        let mut f = feeder();
        f.feed(
            &mut t,
            b"\x1b]133;A\x07$ \x1b]133;B\x07x\r\n\x1b]133;C\x07\x1b]133;D;-1\x07\x1b]133;A\x07$ ",
        );
        assert_eq!(prompt_rows(&t)[0].2, Some(ExitStatus::Other));
    }

    #[test]
    fn repeated_marks_never_pile_up_on_a_cell() {
        // R2 N1: an A/C (or A/B/C/D) loop with the cursor parked adds nothing after the first round, and stays fast.
        let mut t = term(40, 8, 100);
        let mut f = feeder();
        f.feed(&mut t, b"x\r\n");
        let cycle = "\x1b]133;A\x07\x1b]133;C\x07\x1b]133;A\x07\x1b]133;B\x07\x1b]133;C\x07\x1b]133;D;1\x07".repeat(1000);
        let start = std::time::Instant::now();
        for _ in 0..100 {
            f.feed(&mut t, cycle.as_bytes());
        }
        let most = (top(&t)..8)
            .map(|l| {
                t.grid()[Line(l)][Column(0)]
                    .zerowidth()
                    .map_or(0, |z| z.len())
            })
            .max()
            .unwrap_or(0);
        assert!(most <= 8, "{most} zero-width characters on one cell");
        assert!(start.elapsed() < std::time::Duration::from_secs(10));
        // A cell that remote output filled with combining marks gets no marks (and costs constant work to read).
        let mut t = term(40, 8, 100);
        let mut f = feeder();
        let combining = format!("a{}\r\n", "\u{0301}".repeat(200));
        f.feed(&mut t, combining.as_bytes());
        f.feed(&mut t, b"\x1b[1;1H\x1b[1B\x1b]133;C\x07");
        assert!(!mark(&t, 0).output_next);
    }

    #[test]
    fn marks_are_ignored_on_the_alternate_screen() {
        let mut t = term(30, 8, 100);
        let mut f = feeder();
        f.feed(
            &mut t,
            b"\x1b[?1049h\x1b]133;A\x07vim$ \x1b]133;B\x07\x1b[?1049l",
        );
        assert!(prompt_rows(&t).is_empty());
    }

    #[test]
    fn jump_lands_exactly_on_prompt_rows() {
        let mut t = term(40, 10, 1000);
        let mut f = feeder();
        for i in 0..30 {
            let out: String = (0..i % 7).map(|k| format!("out {i}.{k}\r\n")).collect();
            f.feed(&mut t, bash_cmd(&format!("cmd {i}"), &out, 0).as_bytes());
        }
        f.feed(&mut t, b"\x1b]133;A\x07$ \x1b]133;B\x07");
        let view_top = |t: &Term<VoidListener>| text(t, -(t.grid().display_offset() as i32));
        let mut seen = Vec::new();
        while marks::jump(&mut t, true) {
            let top = view_top(&t);
            assert!(top.starts_with("$ cmd "), "{top}");
            seen.push(top);
        }
        // Every prompt that can reach the top of the view was visited, newest first.
        assert!(seen.len() >= 25, "{}", seen.len());
        assert_eq!(seen.last().map(String::as_str), Some("$ cmd 0"));
        // And back down.
        let mut down = 0;
        while marks::jump(&mut t, false) {
            down += 1;
            assert!(down < 100);
        }
        assert_eq!(
            t.grid().display_offset(),
            0,
            "next past the last prompt returns to the bottom"
        );
    }

    #[test]
    fn marks_and_links_survive_reflow_and_are_trimmed_with_the_scrollback() {
        let mut t = term(40, 6, 50);
        let mut f = feeder();
        f.feed(
            &mut t,
            b"\x1b]133;A\x07$ \x1b]133;B\x07ls\r\n\x1b]133;C\x07\x1b]8;;https://a.test/doc\x07docs\x1b]8;;\x07 here\r\n\x1b]133;D;3\x07\x1b]133;A\x07$ ",
        );
        let find_link = |t: &Term<VoidListener>| {
            (top(t)..t.screen_lines() as i32).find_map(|l| {
                let c = &t.grid()[Line(l)][Column(0)];
                c.hyperlink().map(|h| (l, h.uri().to_string()))
            })
        };
        let (_, stored) = find_link(&t).expect("linked cell");
        let table = f.links.clone();
        assert_eq!(
            links::resolve(&stored, Some(&table)).as_deref(),
            Some("https://a.test/doc")
        );
        // Narrow then widen: rows reflow, marks and links move with their cells.
        for cols in [12u16, 7, 40] {
            t.resize(Size {
                cols,
                rows: 6,
                cell_width: 8,
                cell_height: 16,
            });
            let p = prompt_rows(&t);
            assert_eq!(p.len(), 2, "cols {cols}: {p:?}");
            assert_eq!(p[0].2, Some(ExitStatus::Code(3)));
            assert!(find_link(&t).is_some(), "cols {cols}");
        }
        // Push everything out of the 50-line scrollback: marks and links go with their rows.
        for i in 0..200 {
            f.feed(&mut t, format!("filler {i}\r\n").as_bytes());
        }
        assert!(prompt_rows(&t).is_empty());
        assert!(find_link(&t).is_none());
    }

    #[test]
    fn copy_and_transcript_are_identical_with_and_without_osc133() {
        // UI_SPEC §16 / R1 answer 6: marks never change what is copied.
        let plain = "$ ls\r\na\r\nb\r\n$ false\r\n$ ";
        let marked = format!(
            "{}{}\x1b]133;A\x07$ \x1b]133;B\x07",
            bash_cmd("ls", "a\r\nb\r\n", 0),
            bash_cmd("false", "", 1)
        );
        let dump = |input: &str| {
            let mut t = term(30, 8, 100);
            let mut f = feeder();
            f.feed(&mut t, input.as_bytes());
            let all = marks::strip(t.bounds_to_string(
                Point::new(Line(top(&t)), Column(0)),
                Point::new(Line(7), t.last_column()),
            ));
            (all, t.grid().cursor.point)
        };
        assert_eq!(dump(plain), dump(&marked));
    }

    #[test]
    fn link_memory_is_bounded_per_session() {
        // M5: a new maximal link on every cell keeps only handles in the grid and a capped table.
        let mut t = term(200, 50, 200);
        let mut f = feeder();
        let uri = format!("https://a.test/{}", "x".repeat(2000));
        let mut chunk = String::new();
        for i in 0..200 {
            chunk += &format!("\x1b]8;;{uri}{i}\x07#");
        }
        for _ in 0..200 {
            f.feed(&mut t, chunk.as_bytes());
        }
        assert!(f.links.bytes() <= links::MAX_LINK_BYTES);
        assert!(f.links.len() <= links::MAX_LINKS);
        let longest = (top(&t)..50)
            .flat_map(|l| (0..200).map(move |c| (l, c)))
            .filter_map(|(l, c)| t.grid()[Line(l)][Column(c)].hyperlink())
            .map(|h| h.uri().len())
            .max()
            .unwrap_or(0);
        assert!(longest <= 24, "cells hold handles only ({longest} bytes)");
    }

    /// Parser-only throughput, vte alone vs filter + vte (design review OSC8_OSC133_R1 S12). Run with
    /// `cargo test --profile fast -p MyTerm-terminal feed_throughput -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn feed_throughput() {
        use std::time::Instant;
        let ascii: Vec<u8> =
            b"drwxr-xr-x  5 user staff  160 Nov 27 10:00 projects and some more text\r\n"
                .repeat(1 << 19);
        let sgr: Vec<u8> =
            b"\x1b[01;34mprojects\x1b[0m  \x1b[32mrun.sh\x1b[0m \x1b[38;5;208mx\x1b[m\r\n"
                .repeat(1 << 19);
        let cjk: Vec<u8> = "漢字かな交じり文のテスト、端末の速度を測る。\r\n"
            .repeat(1 << 18)
            .into_bytes();
        let runs = 5;
        for (name, data) in [("ascii", &ascii), ("sgr-dense", &sgr), ("cjk", &cjk)] {
            let mut results = Vec::new();
            for ours in [false, true] {
                let mut best = Vec::new();
                for _ in 0..runs {
                    let mut t = term(120, 40, 10_000);
                    let mut p: Processor<StdSyncHandler> = Processor::new();
                    let mut f = feeder();
                    let start = Instant::now();
                    for chunk in data.chunks(64 * 1024) {
                        if ours {
                            f.feed(&mut t, chunk);
                        } else {
                            p.advance(&mut t, chunk);
                        }
                    }
                    best.push(start.elapsed().as_secs_f64());
                }
                best.sort_by(f64::total_cmp);
                let median = best[runs / 2];
                let mib = data.len() as f64 / 1048576.0;
                results.push(mib / median);
            }
            eprintln!(
                "{name}: vte {:.0} MiB/s, filter+vte {:.0} MiB/s ({:+.1} %)",
                results[0],
                results[1],
                (results[1] / results[0] - 1.0) * 100.0
            );
        }
    }

    /// Tiny deterministic generator (xorshift), so failures reproduce from the printed seed.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
            &v[(self.next() % v.len() as u64) as usize]
        }
    }

    fn random_input(r: &mut Rng) -> Vec<u8> {
        let tokens: &[&[u8]] = &[
            b"hello ",
            b"\r\n",
            b"\n",
            b"\x1b",
            b"]",
            b"8",
            b";",
            b"133",
            b"A",
            b"D;1",
            b"\x07",
            b"\x18",
            b"\x1a",
            b"\x00",
            b"\\",
            b"\x7f",
            b"\xc3",
            b"\xc3\xa9",
            "漢".as_bytes(),
            b"\x1b[31m",
            b"\x1b[0m",
            b"\x1b[3",
            b"\x1b]0;title\x07",
            b"\x1b]8;;https://a.test/x\x07",
            b"\x1b]8;id=k;https://b.test/y\x1b\\",
            b"\x1b]8;;\x07",
            b"\x1b]133;A\x07",
            b"\x1b]133;B\x1b\\",
            b"\x1b]133;C\x07",
            b"\x1b]133;D;0\x07",
            b"\x1b\n]",
            b"\x1b\x1b]",
            b"\x1bP1$r\x1b\\",
            b"\x1b[?2026h",
            b"\x1b[?2026l",
            b"\x1b(",
            b"https://c.test/",
            b"\x1b]8;;https://c.test/",
            // Invalid targets the filter must never let through (R2 N4).
            b"\x1b]8;;javascript\x07",
            b"\x1b]8;;c:\\x\x07",
            b"\x1b]8;;https://a b/\x07",
            "\x1b]8;;https://\u{202e}x/\x07".as_bytes(),
            b"\x1b]8;;https://a.test/;;;;;;;;;;;;;;;;\x07",
            b"\x1b]\x008;;bad target\x1b\\",
        ];
        let n = 1 + r.next() % 40;
        let mut v = Vec::new();
        for _ in 0..n {
            if r.next().is_multiple_of(10) {
                v.push((r.next() & 0xFF) as u8);
            } else {
                v.extend_from_slice(r.pick(tokens));
            }
        }
        v
    }

    /// Character, fg, bg, flags, zero-width extras, link target.
    type CellView = (char, String, String, u16, Vec<char>, Option<String>);

    /// Cell content compared between the two paths: link targets resolved, mark sentinels ignored.
    fn cells(t: &Term<VoidListener>, table: Option<&LinkTable>) -> Vec<CellView> {
        let mut out = Vec::new();
        for l in top(t)..t.screen_lines() as i32 {
            for c in 0..t.columns() {
                let cell = &t.grid()[Line(l)][Column(c)];
                let zw: Vec<char> = cell
                    .zerowidth()
                    .unwrap_or(&[])
                    .iter()
                    .copied()
                    .filter(|z| !marks::is_sentinel(*z))
                    .collect();
                let link = cell.hyperlink().map(|h| match table {
                    Some(tb) => {
                        links::resolve(h.uri(), Some(tb)).unwrap_or_else(|| "<gone>".into())
                    }
                    None => h.uri().to_string(),
                });
                out.push((
                    cell.c,
                    format!("{:?}", cell.fg),
                    format!("{:?}", cell.bg),
                    cell.flags.bits(),
                    zw,
                    link,
                ));
            }
        }
        out
    }

    #[test]
    fn differential_filter_then_vte_equals_vte_under_random_chunking() {
        // M1 gate: for every input the filter didn't have to change (no invalid / over-long OSC 8, no truncated
        // OSC), filter → vte gives the same grid as vte alone, whatever the chunking; and no cell ever ends up with
        // a link target that fails validation.
        let mut r = Rng(0x9E37_79B9_7F4A_7C15);
        let mut compared = 0;
        for case in 0..10_000 {
            let input = random_input(&mut r);
            let mut cuts = Vec::new();
            let mut i = 0;
            while i < input.len() {
                let end = (i + 1 + (r.next() % 9) as usize).min(input.len());
                cuts.push(i..end);
                i = end;
            }
            // The reference gets the same chunks: vte itself is chunk-dependent around split UTF-8 sequences
            // (`é` cut between its bytes, then ESC), which is not what this test is about.
            let mut reference = term(20, 6, 50);
            let mut p: Processor<StdSyncHandler> = Processor::new();
            for c in &cuts {
                p.advance(&mut reference, &input[c.clone()]);
            }
            p.stop_sync(&mut reference);

            let mut ours = term(20, 6, 50);
            let mut f = feeder();
            // Raw bytes: this test compares the OSC filter against vte itself, not the incoming charset.
            let raw = CharsetSlot::default();
            raw.set(Charset::Utf8);
            f.share_charset(raw);
            for c in &cuts {
                f.feed(&mut ours, &input[c.clone()]);
            }
            f.flush_sync(&mut ours, true);

            let table = f.links.clone();
            for l in top(&ours)..6 {
                for c in 0..20 {
                    if let Some(h) = ours.grid()[Line(l)][Column(c)].hyperlink() {
                        // Every link vte stored is one of our handles (R2 N4): nothing raw got through.
                        assert!(
                            crate::osc_filter::parse_handle(h.uri()).is_some(),
                            "case {case}: raw link target {:?} in a cell",
                            h.uri()
                        );
                        if let Some(u) = links::resolve(h.uri(), Some(&table)) {
                            assert!(valid_uri(u.as_bytes()), "case {case}: {u:?}");
                        }
                    }
                }
            }
            let s = f.stats();
            if s.links_dropped == 0 && s.osc_truncated == 0 {
                compared += 1;
                assert_eq!(
                    cells(&ours, Some(&table)),
                    cells(&reference, None),
                    "case {case}: input {:?}",
                    String::from_utf8_lossy(&input)
                );
                assert_eq!(
                    ours.grid().cursor.point,
                    reference.grid().cursor.point,
                    "case {case}"
                );
            }
        }
        assert!(compared > 1500, "only {compared} cases compared");
    }

    /// QA W-S-1 (issue #175 follow-up): ConPTY's start-up frame (Windows Terminal's sequence: win32-input and focus
    /// modes, hide cursor, ED 2, SGR 0, home, then the prompt) left one blank row in the history of every fresh tab.
    const CONPTY_START: &[u8] = b"\x1b[?9001h\x1b[?1004h\x1b[?25l\x1b[2J\x1b[m\x1b[HPS C:\\Users\\qa> \x1b]0;C:\\WINDOWS\\System32\\WindowsPowerShell\\v1.0\\powershell.exe\x07\x1b[?25h";

    #[test]
    fn conpty_start_up_leaves_no_history() {
        let mut t = term(100, 30, 1000);
        let mut f = feeder();
        f.feed(&mut t, CONPTY_START);
        assert_eq!(t.grid().history_size(), 0);
        assert_eq!(text(&t, 0), "PS C:\\Users\\qa>");
        // Upstream, without the fix: ED 2 on a blank screen scrolls one blank row up. If this ever fails, alacritty
        // fixed it and `drop_blank_history` may be unneeded.
        let mut raw = term(100, 30, 1000);
        let mut p: Processor<StdSyncHandler> = Processor::new();
        p.advance(&mut raw, CONPTY_START);
        assert_eq!(raw.grid().history_size(), 1);
        assert!(drop_blank_history(&mut raw));
        assert_eq!(raw.grid().history_size(), 0);
    }

    #[test]
    fn a_clear_of_a_blank_screen_saves_nothing() {
        let mut t = term(80, 24, 1000);
        let mut f = feeder();
        for clear in [
            &b"\x1b[2J"[..],
            b"\x1b[12;1H\x1b[2J",
            b"\x1b[3J\x1b[2J",
            b"\x1b[H\x1b[2J\x1b[3J",
        ] {
            f.feed(&mut t, clear);
            assert_eq!(t.grid().history_size(), 0, "{clear:?}");
        }
    }

    #[test]
    fn a_shrink_resize_of_an_empty_session_saves_nothing() {
        // Cursor at the top (a fresh session) and moved to the bottom row without writing anything.
        for setup in [&b""[..], b"\x1b[30;1H", CONPTY_START] {
            let mut t = term(100, 30, 1000);
            let mut f = feeder();
            f.feed(&mut t, setup);
            t.resize(Size {
                cols: 80,
                rows: 20,
                cell_width: 8,
                cell_height: 16,
            });
            drop_blank_history(&mut t);
            assert_eq!(t.grid().history_size(), 0, "{setup:?}");
            t.resize(Size {
                cols: 120,
                rows: 40,
                cell_width: 8,
                cell_height: 16,
            });
            drop_blank_history(&mut t);
            assert_eq!(t.grid().history_size(), 0, "{setup:?} grown");
        }
    }

    /// Real output stays: written rows, a clear of a written screen (saved, as Windows Terminal and VTE do), rows
    /// with only a background colour, and blank lines a program printed when they are more than a screen.
    #[test]
    fn real_history_is_kept() {
        let mut f = feeder();
        let mut t = term(20, 10, 1000);
        f.feed(&mut t, b"prompt$ \r\n");
        f.feed(&mut t, "\r\n".repeat(30).as_bytes());
        assert!(t.grid().history_size() > 10, "a prompt and blank lines");
        let mut t = term(20, 10, 1000);
        f.feed(&mut t, b"one\r\ntwo\r\nthree\x1b[2J");
        assert_eq!(t.grid().history_size(), 3, "ED 2 saves the written rows");
        let mut t = term(20, 10, 1000);
        f.feed(&mut t, b"\x1b[44m\x1b[2J\x1b[m");
        f.feed(&mut t, b"\x1b[H\x1b[2J");
        assert_eq!(
            t.grid().history_size(),
            10,
            "coloured rows are written rows"
        );
        let mut t = term(20, 10, 1000);
        f.feed(&mut t, "\r\n".repeat(40).as_bytes());
        assert_eq!(
            t.grid().history_size(),
            31,
            "more than a screen of blank lines is output"
        );
        let mut t = term(20, 10, 1000);
        f.feed(&mut t, b"x\x1b[12;1H");
        f.feed(&mut t, "\r\n".repeat(5).as_bytes());
        t.resize(Size {
            cols: 20,
            rows: 5,
            cell_width: 8,
            cell_height: 16,
        });
        assert!(!drop_blank_history(&mut t));
        assert_eq!(text(&t, -(t.grid().history_size() as i32)), "x");
    }

    /// An answerback config with `text` and a sink that records every string sent to the peer.
    fn answerback(text: Option<&str>) -> (Answerback, Arc<Mutex<Vec<String>>>) {
        let ab = Answerback::default();
        ab.set(text.map(str::to_owned));
        let sent = Arc::new(Mutex::new(Vec::new()));
        let sent_cb = sent.clone();
        ab.set_sink(Some(Arc::new(move |bytes: &[u8]| {
            sent_cb
                .lock()
                .unwrap()
                .push(String::from_utf8_lossy(bytes).into_owned());
        })));
        (ab, sent)
    }

    /// TERM-016 acceptance 3: ENQ (0x05) answers with the configured string.
    #[test]
    fn enq_triggers_answerback() {
        let (ab, sent) = answerback(Some("MYTERM\r\n"));
        let mut f = feeder();
        f.share_answerback(ab);
        let mut t = term(20, 10, 1000);
        f.feed(&mut t, b"\x05");
        assert_eq!(*sent.lock().unwrap(), vec!["MYTERM\r\n".to_string()]);
    }

    #[test]
    fn each_enq_is_answered() {
        let (ab, sent) = answerback(Some("M"));
        let mut f = feeder();
        f.share_answerback(ab);
        let mut t = term(20, 10, 1000);
        f.feed(&mut t, b"a\x05b\x05c\x05");
        assert_eq!(sent.lock().unwrap().len(), 3);
    }

    #[test]
    fn no_enq_does_not_answer() {
        let (ab, sent) = answerback(Some("MYTERM\r\n"));
        let mut f = feeder();
        f.share_answerback(ab);
        let mut t = term(20, 10, 1000);
        f.feed(&mut t, b"hello\r\n");
        assert!(sent.lock().unwrap().is_empty());
    }

    #[test]
    fn answerback_none_does_not_answer() {
        let (ab, sent) = answerback(None);
        let mut f = feeder();
        f.share_answerback(ab);
        let mut t = term(20, 10, 1000);
        f.feed(&mut t, b"\x05");
        assert!(sent.lock().unwrap().is_empty());
    }

    #[test]
    fn no_sink_does_not_answer() {
        let ab = Answerback::default();
        ab.set(Some("MYTERM\r\n".into()));
        let mut f = feeder();
        f.share_answerback(ab);
        // No sink set: ENQ must not panic.
        let mut t = term(20, 10, 1000);
        f.feed(&mut t, b"\x05");
    }

    /// The session sets the string after the feeder exists (the shared handle reaches the feeder's thread).
    #[test]
    fn answerback_set_after_sharing_reaches_the_feeder() {
        let (ab, sent) = answerback(None);
        let mut f = feeder();
        f.share_answerback(ab.clone());
        ab.set(Some("LATE".into()));
        let mut t = term(20, 10, 1000);
        f.feed(&mut t, b"\x05");
        assert_eq!(*sent.lock().unwrap(), vec!["LATE".to_string()]);
    }

    fn shown(f: &mut Feeder, chunks: &[&[u8]]) -> String {
        let mut t = term(40, 6, 1000);
        for chunk in chunks {
            f.feed(&mut t, chunk);
        }
        (0..t.screen_lines() as i32)
            .map(|line| text(&t, line))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// TERM-016 acceptance 4: the default ISO-8859-1 mode renders valid UTF-8 and stray Latin-1 bytes alike.
    #[test]
    fn default_charset_renders_utf8_and_latin1() {
        let mut f = feeder();
        let text = shown(&mut f, &[b"caf\xc3\xa9 \xe9 \xa9 100\xb0"]);
        assert!(text.contains("café é © 100°"), "{text}");
    }

    #[test]
    fn utf8_split_across_chunks_still_renders() {
        let mut f = feeder();
        let text = shown(&mut f, &[b"caf\xc3", b"\xa9 \xe2\x9c", b"\x93"]);
        assert!(text.contains("café ✓"), "{text}");
    }

    #[test]
    fn cp437_charset_maps_high_bytes_to_glyphs() {
        let ab = CharsetSlot::default();
        ab.set(Charset::Cp437);
        let mut f = feeder();
        f.share_charset(ab);
        let text = shown(&mut f, &[b"caf\x82 \xdb\xb2\xc9\xcd\xbb \xc3\xa9"]);
        assert!(text.contains("café █▓╔═╗ ├⌐"), "{text}");
    }

    #[test]
    fn cp1252_charset_maps_high_bytes_to_glyphs() {
        let ab = CharsetSlot::default();
        ab.set(Charset::Cp1252);
        let mut f = feeder();
        f.share_charset(ab);
        let text = shown(&mut f, &[b"\x80 100\x93a\x94 \xe9"]);
        assert!(text.contains("€ 100“a” é"), "{text}");
    }

    /// A charset set after sharing reaches the feeder's thread.
    #[test]
    fn charset_set_after_sharing_reaches_the_feeder() {
        let slot = CharsetSlot::default();
        let mut f = feeder();
        f.share_charset(slot.clone());
        assert_eq!(slot.get(), Charset::Iso8859_1);
        slot.set(Charset::Cp437);
        let text = shown(&mut f, &[b"\x82"]);
        assert_eq!(text.trim(), "é");
    }
}
