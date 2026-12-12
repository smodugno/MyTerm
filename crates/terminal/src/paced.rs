//! Paced paste (TERM-104, MobaXterm's "Paste delay"): a paste cut into pieces that are sent with a pause between
//! them, for serial consoles and network gear that lose input arriving faster than they read it.
//!
//! Only the cutting is here; the pauses are the caller's (the UI runs them on a timer, never by blocking a thread).
//! The paste guard (TERM-009) runs before any of this.

use std::time::Duration;

/// How a paste is paced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pace {
    /// One line at a time (up to and including its CR), `delay` before each line but the first.
    Lines { delay: Duration },
    /// At most `bytes` bytes at a time (whole characters only), `delay` before each chunk but the first.
    Chunks { bytes: usize, delay: Duration },
    /// One line at a time, each after output arrived since the previous one was sent (its echo); no output within
    /// `timeout` stops the paste.
    Echo { timeout: Duration },
}

/// The smallest chunk: a chunk holds whole characters, and one character is up to 4 bytes of UTF-8.
pub const MIN_CHUNK: usize = 4;

const BRACKET_OPEN: &[u8] = b"\x1b[200~";
const BRACKET_CLOSE: &[u8] = b"\x1b[201~";

/// A paste cut into pieces. `prefix` goes right before the first piece and `suffix` right after the last, without
/// a pause (the bracketed-paste markers, empty when the mode is off); `delay` comes before every piece but the first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paced {
    pub prefix: Vec<u8>,
    pub pieces: Vec<Vec<u8>>,
    pub suffix: Vec<u8>,
    pub delay: Duration,
    /// Cut by lines (else by chunks).
    pub lines: bool,
    /// Wait for output before each line but the first, at most this long (else pause `delay`).
    pub echo: Option<Duration>,
}

/// Pasted text as it goes to the session: newlines become CR like a typed Enter, and ESC is dropped so the text
/// can't close a bracketed paste early.
pub fn clean(text: &str) -> String {
    text.replace("\r\n", "\r")
        .replace('\n', "\r")
        .chars()
        .filter(|c| *c != '\x1b')
        .collect()
}

/// Cuts `text` (cleaned as [`clean`] does) by `pace`. `bracketed`: the session is in bracketed-paste mode, so the
/// markers go around the whole paste (never inside a piece).
pub fn plan(text: &str, bracketed: bool, pace: Pace) -> Paced {
    let clean = clean(text);
    let (pieces, delay, lines, echo) = match pace {
        Pace::Lines { delay } => (by_lines(&clean), delay, true, None),
        Pace::Chunks { bytes, delay } => {
            (by_chunks(&clean, bytes.max(MIN_CHUNK)), delay, false, None)
        }
        Pace::Echo { timeout } => (by_lines(&clean), Duration::ZERO, true, Some(timeout)),
    };
    let (prefix, suffix) = if bracketed && !pieces.is_empty() {
        (BRACKET_OPEN.to_vec(), BRACKET_CLOSE.to_vec())
    } else {
        (Vec::new(), Vec::new())
    };
    Paced {
        prefix,
        pieces,
        suffix,
        delay,
        lines,
        echo,
    }
}

fn by_lines(s: &str) -> Vec<Vec<u8>> {
    s.split_inclusive('\r')
        .map(|l| l.as_bytes().to_vec())
        .collect()
}

fn by_chunks(s: &str, max: usize) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut cur = Vec::new();
    for ch in s.chars() {
        let mut buf = [0u8; 4];
        let b = ch.encode_utf8(&mut buf).as_bytes();
        if !cur.is_empty() && cur.len() + b.len() > max {
            out.push(std::mem::take(&mut cur));
        }
        cur.extend_from_slice(b);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS50: Duration = Duration::from_millis(50);

    #[test]
    fn lines_are_cut_after_each_enter_and_escapes_are_dropped() {
        let p = plan("one\ntwo\r\nth\x1bree", false, Pace::Lines { delay: MS50 });
        assert_eq!(
            p.pieces,
            vec![b"one\r".to_vec(), b"two\r".to_vec(), b"three".to_vec()]
        );
        assert!(p.lines && p.prefix.is_empty() && p.suffix.is_empty());
        assert_eq!(p.delay, MS50);
    }

    /// TERM-104 acceptance 1: every chunk is at most the set size, holds whole characters, and together they are
    /// exactly the paste.
    #[test]
    fn chunks_are_never_larger_than_the_set_size_nor_cut_a_character() {
        let text = "aé€😀bcdefghij\nklm";
        for size in [4usize, 5, 7, 16] {
            let p = plan(
                text,
                false,
                Pace::Chunks {
                    bytes: size,
                    delay: MS50,
                },
            );
            assert!(
                p.pieces.iter().all(|c| c.len() <= size),
                "{size}: {:?}",
                p.pieces
            );
            assert!(p.pieces.iter().all(|c| std::str::from_utf8(c).is_ok()));
            assert_eq!(p.pieces.concat(), clean(text).into_bytes());
            assert!(!p.lines);
        }
        // Below the minimum the minimum is used: a 4-byte character still fits.
        let p = plan(
            "😀😀",
            false,
            Pace::Chunks {
                bytes: 1,
                delay: MS50,
            },
        );
        assert_eq!(p.pieces.len(), 2);
    }

    #[test]
    fn bracketed_markers_go_around_the_whole_paste_never_inside_a_piece() {
        let p = plan("a\nb\n", true, Pace::Lines { delay: MS50 });
        assert_eq!(p.prefix, BRACKET_OPEN);
        assert_eq!(p.suffix, BRACKET_CLOSE);
        assert_eq!(p.pieces, vec![b"a\r".to_vec(), b"b\r".to_vec()]);
        assert!(p.pieces.iter().all(|c| !c.contains(&0x1b)));
    }

    #[test]
    fn echo_mode_cuts_by_lines_and_carries_its_timeout() {
        let p = plan("a\nb", true, Pace::Echo { timeout: MS50 });
        assert_eq!(p.pieces, vec![b"a\r".to_vec(), b"b".to_vec()]);
        assert!(p.lines);
        assert_eq!(p.echo, Some(MS50));
        assert_eq!(
            p.prefix, BRACKET_OPEN,
            "bracketed paste stays on around the lines"
        );
        assert_eq!(plan("a", false, Pace::Lines { delay: MS50 }).echo, None);
    }

    #[test]
    fn an_empty_paste_has_nothing_to_send() {
        let p = plan("", true, Pace::Lines { delay: MS50 });
        assert!(p.pieces.is_empty() && p.prefix.is_empty() && p.suffix.is_empty());
        assert!(
            plan(
                "\x1b",
                false,
                Pace::Chunks {
                    bytes: 8,
                    delay: MS50
                }
            )
            .pieces
            .is_empty()
        );
    }
}
