//! Screen-reader support for terminal output (TERM-013): an accessible view of the visible buffer and
//! coalesced polite announcements of new output.
//!
//! Pure data, so the text and the coalescing can be unit-tested without a window; the terminal pane exposes
//! it through GPUI's accessibility nodes (`terminal_view.rs`).

use std::time::Duration;

/// Longest accessible buffer value exposed, in characters: the tail of the visible screen.
pub const MAX_BUFFER_CHARS: usize = 16_384;
/// Longest text in one announcement, in characters: the tail of the new output.
pub const MAX_ANNOUNCE_CHARS: usize = 2_000;
/// New output is announced at most once in this window; everything that arrives inside it is coalesced
/// into one polite announcement. Matches the toast coalescing window (UI_SPEC §21) and stays polite.
pub const ANNOUNCE_INTERVAL: Duration = Duration::from_millis(500);

/// The visible terminal buffer as text for assistive technology: each row's trailing grid padding is
/// trimmed, leading and trailing blank rows are dropped, a run of blank rows is collapsed to one empty
/// line, rows are joined with `\n`, and the text is bounded to the tail of the screen.
pub fn buffer_text<'a>(lines: impl IntoIterator<Item = &'a str>) -> String {
    let mut out = String::new();
    let mut blank_run = 0usize;
    for line in lines {
        let trimmed = line.trim_end_matches([' ', '\t', '\0']);
        if trimmed.is_empty() {
            if !out.is_empty() {
                blank_run = 1;
            }
            continue;
        }
        if !out.is_empty() {
            for _ in 0..blank_run {
                out.push('\n');
            }
            out.push('\n');
        }
        out.push_str(trimmed);
        blank_run = 0;
    }
    tail_chars(&out, MAX_BUFFER_CHARS, true)
}

/// The new output to announce between the previously announced buffer text `previous` and the current
/// `current`. Handles a terminal that appends lines, changes the last line in place, and scrolls (when a
/// suffix of `previous` becomes a prefix of `current` only the lines below it are new). Bounded to the tail.
pub fn announce_delta(previous: &str, current: &str) -> String {
    if current == previous || current.is_empty() {
        return String::new();
    }
    let prev: Vec<&str> = previous.lines().collect();
    let cur: Vec<&str> = current.lines().collect();
    let mut start = 0usize;
    // Scroll: the longest suffix of what was announced that is now the top of the screen.
    let max_k = prev.len().min(cur.len());
    for k in (1..=max_k).rev() {
        if prev[prev.len() - k..] == cur[..k] {
            start = k;
            break;
        }
    }
    if start == 0 {
        // Append or redraw: skip the lines that did not change at all.
        while start < prev.len() && start < cur.len() && prev[start] == cur[start] {
            start += 1;
        }
    }
    if start >= cur.len() {
        return String::new();
    }
    tail_chars(&cur[start..].join("\n"), MAX_ANNOUNCE_CHARS, true)
}

/// At most `max` characters from the end of `s`, starting at a line boundary when there is one so a row
/// is never cut mid-text unless the line itself is longer than the budget.
fn tail_chars(s: &str, max: usize, on_line: bool) -> String {
    let count = s.chars().count();
    if count <= max {
        return s.to_string();
    }
    let skip = count - max;
    let byte = s.char_indices().nth(skip).map_or(s.len(), |(i, _)| i);
    let tail = &s[byte..];
    if on_line && let Some(i) = tail.find('\n') {
        let rest = &tail[i + 1..];
        if !rest.is_empty() {
            return rest.to_string();
        }
    }
    tail.to_string()
}

/// One coalesced polite announcement: a fresh sequence number (so each announcement is a new live-region
/// node for assistive technology, even when its text repeats) and the text to announce.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Announcement {
    pub seq: u64,
    pub text: String,
}

/// Coalescing state for output announcements. The pane owns the one-shot timer (`ANNOUNCE_INTERVAL`)
/// and calls [`Announcer::flush`] when it fires; this type only decides what text is new.
#[derive(Debug, Default)]
pub struct Announcer {
    /// The buffer text the next announcement is compared against; `None` until assistive technology is
    /// first seen active (existing screen content is not announced, only output arriving afterwards).
    baseline: Option<String>,
    /// The last buffer text seen on a frame.
    latest: String,
    /// The latest announcement exposed to assistive technology.
    current: Option<Announcement>,
    seq: u64,
}

impl Announcer {
    /// Records the visible buffer on a frame with assistive technology active. Returns `true` the first
    /// time (the baseline is set to this buffer, so existing content is not announced).
    pub fn see(&mut self, buffer: &str) -> bool {
        let first = self.baseline.is_none();
        if first {
            self.baseline = Some(buffer.to_string());
        }
        self.latest.clear();
        self.latest.push_str(buffer);
        first
    }

    /// Whether assistive technology has been seen active (a baseline exists).
    pub fn is_synced(&self) -> bool {
        self.baseline.is_some()
    }

    /// Whether new output arrived since the baseline: there is something to flush (the pane arms its
    /// coalescing timer only while this is true, so an idle pane never arms anything).
    pub fn has_pending(&self) -> bool {
        self.baseline
            .as_deref()
            .is_some_and(|previous| previous != self.latest)
    }

    /// Flushes a coalescing window: records a fresh announcement for the new output between the baseline
    /// and the latest visible buffer, then advances the baseline. `None` when nothing new is visible.
    pub fn flush(&mut self) -> Option<Announcement> {
        let previous = self
            .baseline
            .replace(self.latest.clone())
            .unwrap_or_default();
        let text = announce_delta(&previous, &self.latest);
        if text.is_empty() {
            return None;
        }
        self.seq += 1;
        let announcement = Announcement {
            seq: self.seq,
            text,
        };
        self.current = Some(announcement.clone());
        Some(announcement)
    }

    /// The latest announcement, if any.
    pub fn current(&self) -> Option<&Announcement> {
        self.current.as_ref()
    }

    /// Accessibility turned off or the pane is being drawn for a window without it: forget the baseline and
    /// the last announcement so reactivation starts clean.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_text_trims_padding_and_blank_rows() {
        let screen = ["$ ls    ", "a  b   ", "", "   ", "last  ", "        "];
        assert_eq!(buffer_text(screen), "$ ls\na  b\n\nlast");
        assert_eq!(buffer_text(["", "  ", "top", "  "]), "top");
        assert_eq!(buffer_text(Vec::<&str>::new()), "");
        assert_eq!(buffer_text(["   "]), "");
    }

    #[test]
    fn buffer_text_keeps_the_tail_and_whole_rows() {
        let many: Vec<String> = (1..=2000).map(|i| format!("line {i}")).collect();
        let text = buffer_text(many.iter().map(String::as_str));
        assert!(text.chars().count() <= MAX_BUFFER_CHARS);
        assert!(text.ends_with("line 2000"));
        assert!(text.lines().next().is_some_and(|l| l.starts_with("line ")));
        assert!(!text.starts_with("line 1\n"), "oldest lines are dropped");
        // One giant line: keep its tail by characters, not bytes (non-ASCII stays valid).
        let giant = "é".repeat(MAX_BUFFER_CHARS + 10);
        let text = buffer_text([giant.as_str()]);
        assert_eq!(text.chars().count(), MAX_BUFFER_CHARS);
        assert!(text.chars().all(|c| c == 'é'));
    }

    #[test]
    fn delta_reports_appended_and_changed_lines_only() {
        assert_eq!(announce_delta("", "$ ls\nout"), "$ ls\nout");
        assert_eq!(announce_delta("$ ls\nout", "$ ls\nout"), "");
        assert_eq!(announce_delta("$ ls", "$ ls\nfile1\nfile2"), "file1\nfile2");
        // The last line grew in place (typing / a progress line), then new lines arrived.
        assert_eq!(
            announce_delta("$ ec", "$ echo hi\nhi"),
            "$ echo hi\nhi",
            "a changed line is part of the new output"
        );
        assert_eq!(announce_delta("a\na", "a\na\nb"), "b");
    }

    #[test]
    fn delta_follows_a_scrolling_screen() {
        let prev = "1\n2\n3\n4";
        let cur = "2\n3\n4\n5";
        assert_eq!(announce_delta(prev, cur), "5");
        let cur = "3\n4\n5\n6";
        assert_eq!(announce_delta(prev, cur), "5\n6");
        // A full screen of brand new lines: bounded to the tail.
        let prev: String = (1..=50).map(|i| format!("old {i}\n")).collect();
        let cur: String = (1..=50).map(|i| format!("new {i}\n")).collect();
        let delta = announce_delta(prev.trim_end(), cur.trim_end());
        assert!(delta.chars().count() <= MAX_ANNOUNCE_CHARS);
        assert!(delta.ends_with("new 50"));
    }

    #[test]
    fn announcer_sets_a_baseline_and_numbers_each_announcement() {
        let mut a = Announcer::default();
        assert!(!a.is_synced());
        assert!(a.see("$ "), "first sight sets the baseline");
        assert!(a.is_synced());
        assert!(!a.see("$ "), "later frames only update the latest buffer");
        assert_eq!(a.flush(), None, "no new output yet");
        assert!(a.current().is_none());

        // Several chunks arriving inside one window coalesce into one flush: the latest screen wins.
        a.see("$ ls\nfile1");
        assert!(a.has_pending(), "output arrived after the baseline");
        a.see("$ ls\nfile1\nfile2");
        assert!(a.has_pending());
        let first = a.flush().expect("one coalesced announcement");
        assert_eq!(first.seq, 1);
        assert_eq!(first.text, "$ ls\nfile1\nfile2");
        assert_eq!(a.current(), Some(&first));
        assert!(!a.has_pending());
        assert_eq!(a.flush(), None, "nothing more to announce");

        // Identical output later is announced again because it differs from the new baseline.
        a.see("$ ls\nfile1\nfile2\n$ ");
        assert!(a.has_pending());
        let prompt = a.flush().expect("prompt line");
        assert_eq!(prompt.seq, 2);
        assert_eq!(prompt.text, "$ ");
        assert!(!a.has_pending());
        // The same text repeated on screen still gets a fresh seq (a new live-region node).
        a.see("$ ls\nfile1\nfile2\n$ \nok");
        assert!(a.has_pending());
        let next = a.flush().expect("ok");
        assert_eq!(next.seq, 3);
        assert_eq!(next.text, "ok");
        assert!(!a.has_pending());
        // Seeing the same screen again (idle) leaves nothing pending and no new announcement.
        assert!(!a.see("$ ls\nfile1\nfile2\n$ \nok"));
        assert!(!a.has_pending());
        assert!(a.current().is_some());

        a.reset();
        assert!(a.current().is_none());
        assert!(!a.is_synced());
        assert!(!a.has_pending());
    }
}
