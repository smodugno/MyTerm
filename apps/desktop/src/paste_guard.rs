//! The paste guard's decision (TERM-009 / SAFE-101, UI_SPEC §5): which pastes wait for a deliberate Enter.
//!
//! Everywhere: a paste of more than one line, or one carrying hidden or control characters (zero-width, bidi,
//! C0/C1 controls other than tab, CR and LF).
//!
//! On PROD (BUG-021, RC1 S7.03): also any paste with a line break anywhere, including one line that only *ends* in
//! a newline. RC1 trimmed trailing newlines before counting lines, so `rm -rf /tmp/x⏎` was one line and ran without a
//! question. A line break is every character a terminal or a shell may treat as the end of a command line: LF, CR,
//! CR LF, vertical tab, form feed, NEL (U+0085), LINE SEPARATOR (U+2028) and PARAGRAPH SEPARATOR (U+2029). A lone CR
//! counts as a break too (RC1 counted lines with `str::lines`, which doesn't split on it), everywhere, not only on
//! PROD.
//!
//! Every way text reaches a pane goes through [`check`]: ⌘V / Ctrl+Shift+V / Shift+Insert (and so bracketed paste,
//! which is applied after the guard), a paste mirrored to the pane by multi-input (a PROD receiver asks for itself),
//! and any later mouse-button paste. There is no drag-and-drop of text onto a terminal.

/// What a paste carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PasteCheck {
    /// Lines once trailing breaks are ignored (an empty paste is 0).
    pub lines: usize,
    /// Line breaks anywhere (CR LF counts once).
    pub breaks: usize,
    /// Hidden or control characters (see [`is_hidden`]).
    pub hidden: usize,
}

impl PasteCheck {
    /// Whether this paste waits for Enter on the card. `prod`: the receiving pane is a PROD session.
    pub fn needs_confirm(&self, prod: bool) -> bool {
        self.lines > 1 || self.hidden > 0 || (prod && self.breaks > 0)
    }
}

/// Whether `ch` ends a line for a terminal or shell.
pub fn is_break(ch: char) -> bool {
    matches!(
        ch,
        '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// Characters a paste should never carry silently (SAFE-101 v1.0 subset): C0/C1 controls except tab/CR/LF,
/// zero-width characters and bidirectional overrides.
pub fn is_hidden(ch: char) -> bool {
    (ch.is_control() && !matches!(ch, '\t' | '\n' | '\r'))
        || matches!(ch, '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{FEFF}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

pub fn check(text: &str) -> PasteCheck {
    let mut breaks = 0;
    let mut hidden = 0;
    let mut after_cr = false;
    let mut any_text = false;
    for ch in text.chars() {
        if is_hidden(ch) {
            hidden += 1;
        }
        if is_break(ch) {
            // CR LF is one break.
            if !(ch == '\n' && after_cr) {
                breaks += 1;
            }
            after_cr = ch == '\r';
        } else {
            after_cr = false;
            any_text = true;
        }
    }
    // Lines between breaks, ignoring the breaks at the very end: `a\n\nb` is three, `ls\n` one, `\n\n` none.
    let lines = if any_text {
        breaks - trailing_breaks(text) + 1
    } else {
        0
    };
    PasteCheck {
        lines,
        breaks,
        hidden,
    }
}

/// Breaks at the end of `text` (CR LF counts once).
fn trailing_breaks(text: &str) -> usize {
    let mut n = 0;
    let mut chars = text.chars().rev().peekable();
    while let Some(&ch) = chars.peek() {
        if !is_break(ch) {
            break;
        }
        chars.next();
        if ch == '\n' && chars.peek() == Some(&'\r') {
            chars.next();
        }
        n += 1;
    }
    n
}

/// Most lines [`preview`] shows.
pub const PREVIEW_LINES: usize = 8;
/// Most characters [`preview`] shows on one line.
pub const PREVIEW_COLUMNS: usize = 80;
/// Marks a line that ends in a line break: it runs as soon as it arrives.
const BREAK_MARK: char = '\u{23CE}';

/// The text a paste will carry, for the confirmation card (#226): what you are about to send, not only how much.
///
/// - Each line that ends in a line break is marked with `⏎`; a last line without it stays on the prompt, unrun.
/// - Hidden and control characters are written out as `<U+200B>`, so the preview can't hide what the guard asks
///   about (zero-width, bidi overrides and escape sequences would otherwise be invisible or change the layout).
/// - A tab is shown as `→`.
/// - At most [`PREVIEW_LINES`] lines of [`PREVIEW_COLUMNS`] characters; the rest is counted ("… 12 more lines",
///   "…" at the end of a cut line). The scan allocates only for what it shows, so a huge paste stays cheap.
pub fn preview(text: &str) -> String {
    let mut out = String::new();
    let mut shown = 0usize;
    let mut total = 0usize;
    let mut line = String::new();
    let mut columns = 0usize;
    let mut cut = false;
    let mut after_cr = false;
    let mut open = false; // a line has started and not been closed by a break

    let mut close = |line: &mut String, columns: &mut usize, cut: &mut bool, terminated: bool| {
        total += 1;
        if shown < PREVIEW_LINES {
            if shown > 0 {
                out.push('\n');
            }
            out.push_str(line);
            if *cut {
                out.push('\u{2026}');
            }
            if terminated {
                if !line.is_empty() {
                    out.push(' ');
                }
                out.push(BREAK_MARK);
            }
            shown += 1;
        }
        line.clear();
        *columns = 0;
        *cut = false;
    };

    for ch in text.chars() {
        if is_break(ch) {
            // CR LF is one break.
            if ch == '\n' && after_cr {
                after_cr = false;
                continue;
            }
            after_cr = ch == '\r';
            close(&mut line, &mut columns, &mut cut, true);
            open = false;
            continue;
        }
        after_cr = false;
        open = true;
        if columns >= PREVIEW_COLUMNS {
            cut = true;
            continue;
        }
        if ch == '\t' {
            line.push('\u{2192}');
            columns += 1;
        } else if is_hidden(ch) {
            let shown_as = format!("<U+{:04X}>", ch as u32);
            columns += shown_as.chars().count();
            line.push_str(&shown_as);
        } else {
            line.push(ch);
            columns += 1;
        }
    }
    if open {
        close(&mut line, &mut columns, &mut cut, false);
    }
    if total > shown {
        let more = total - shown;
        out.push_str(&format!(
            "\n\u{2026} {more} more line{}",
            if more == 1 { "" } else { "s" }
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const BREAKS: [&str; 8] = [
        "\n", "\r", "\r\n", "\u{0B}", "\u{0C}", "\u{85}", "\u{2028}", "\u{2029}",
    ];

    /// BUG-021 (RC1 S7.03): one command ending in a newline is pasted into PROD only after Enter.
    #[test]
    fn one_line_ending_in_a_newline_asks_on_prod() {
        for b in BREAKS {
            let c = check(&format!("rm -rf /tmp/x{b}"));
            assert_eq!(c.lines, 1, "{b:?}");
            assert!(c.needs_confirm(true), "PROD must ask for {b:?}");
        }
        // Not PROD: one line with a plain trailing newline still goes straight in (unchanged behaviour).
        assert!(!check("ls -l\n").needs_confirm(false));
        assert!(!check("ls -l\r\n").needs_confirm(false));
    }

    #[test]
    fn a_plain_word_never_asks() {
        for prod in [false, true] {
            assert!(!check("hostname").needs_confirm(prod));
            assert!(!check("").needs_confirm(prod));
            assert!(!check("echo \tTAB").needs_confirm(prod));
        }
    }

    /// A lone CR separates two commands for a shell: two lines everywhere (RC1 counted one).
    #[test]
    fn a_lone_carriage_return_is_two_lines_everywhere() {
        let c = check("ls\rrm -rf /");
        assert_eq!(c.lines, 2);
        assert!(c.needs_confirm(false));
        let c = check("ls\u{2028}rm -rf /");
        assert_eq!(c.lines, 2);
        assert!(c.needs_confirm(false));
    }

    #[test]
    fn lines_are_counted_like_a_reader_would() {
        assert_eq!(check("a\nb\n").lines, 2);
        assert_eq!(check("a\n\nb").lines, 3);
        assert_eq!(check("a\r\nb\r\n\r\n").lines, 2);
        assert_eq!(check("\n\n").lines, 0);
        assert_eq!(check("\n\n").breaks, 2);
        assert!(
            check("\n").needs_confirm(true),
            "a bare Enter is still an Enter on PROD"
        );
        assert_eq!(check("a\r\nb").breaks, 1);
    }

    /// #226: the card shows the text, and marks which lines run on arrival.
    #[test]
    fn the_preview_shows_the_text_and_marks_the_lines_that_run() {
        assert_eq!(preview("ls -l"), "ls -l");
        assert_eq!(preview("rm -rf /tmp/x\n"), "rm -rf /tmp/x \u{23CE}");
        assert_eq!(preview("a\nb"), "a \u{23CE}\nb");
        assert_eq!(preview("a\r\nb\r\n"), "a \u{23CE}\nb \u{23CE}");
        assert_eq!(preview("a\n\nb"), "a \u{23CE}\n\u{23CE}\nb");
        assert_eq!(preview(""), "");
        // Every kind of break splits lines, as the guard counts them.
        for b in BREAKS {
            assert_eq!(preview(&format!("a{b}b")), "a \u{23CE}\nb", "{b:?}");
        }
    }

    /// The preview can't hide what the guard asks about: hidden and control characters are written out.
    #[test]
    fn the_preview_writes_hidden_characters_out() {
        assert_eq!(preview("a\u{200B}b"), "a<U+200B>b");
        assert_eq!(preview("x\u{202E}y"), "x<U+202E>y");
        assert_eq!(preview("\u{1B}[2J"), "<U+001B>[2J");
        assert_eq!(preview("a\tb"), "a\u{2192}b");
        // The count on the card and the preview agree: no hidden character is left raw.
        let t = "a\u{200B}\u{202E}\u{1B}b\u{7F}";
        assert_eq!(check(t).hidden, 4);
        assert!(!preview(t).chars().any(is_hidden));
    }

    #[test]
    fn the_preview_is_bounded() {
        let long = "x".repeat(PREVIEW_COLUMNS + 50);
        let p = preview(&long);
        assert_eq!(p.chars().count(), PREVIEW_COLUMNS + 1);
        assert!(p.ends_with('\u{2026}'));

        let many: String = (0..PREVIEW_LINES + 5).map(|i| format!("l{i}\n")).collect();
        let p = preview(&many);
        assert_eq!(p.lines().count(), PREVIEW_LINES + 1);
        assert!(p.ends_with("\u{2026} 5 more lines"), "{p}");
        let p = preview(&format!("{many}last"));
        assert!(p.ends_with("\u{2026} 6 more lines"), "{p}");
        let p = preview(&"l\n".repeat(PREVIEW_LINES + 1));
        assert!(p.ends_with("\u{2026} 1 more line"), "{p}");
    }

    proptest! {
        /// Whatever is pasted, the preview never panics, holds no raw hidden character and stays bounded.
        #[test]
        fn the_preview_is_always_safe_and_bounded(t in any::<String>()) {
            let p = preview(&t);
            prop_assert!(!p.chars().any(is_hidden));
            prop_assert!(p.lines().count() <= PREVIEW_LINES + 1);
            prop_assert!(p.chars().count() <= (PREVIEW_LINES + 1) * (PREVIEW_COLUMNS * 8 + 8));
        }
    }

    /// Every way pasted text reaches a session goes through this guard: `paste_text` (keyboard, menu and the mouse
    /// paste) and `send_paste` (multi-input) check first; `pasted` and the card's Enter are the only other writers,
    /// and all three write through `paste_out` (at once, or paced: TERM-104). A new paste path (a mouse
    /// button, drag and drop) must call `paste_guard::check` too, or this count changes.
    #[test]
    fn every_paste_path_in_the_terminal_goes_through_the_guard() {
        let src = include_str!("terminal_view.rs");
        let code = src.split("#[cfg(test)]\nmod tests").next().unwrap_or(src);
        assert_eq!(
            code.matches("paste_guard::check(").count(),
            2,
            "paste + send_paste"
        );
        assert_eq!(
            code.matches("self.paste_out(").count(),
            3,
            "send_paste, pasted, mirrored Enter"
        );
        assert_eq!(
            code.matches("session.paste(").count(),
            1,
            "paste_out, when the paste isn't paced"
        );
        assert_eq!(
            code.matches("self.pasted(").count(),
            2,
            "paste (no card needed) + card Enter"
        );
        // The PROD flag comes from the pane's own session binding (in `paste_text`, which the Paste action and the
        // mouse paste both call).
        assert!(code.contains("fn paste(&mut self"));
        let paste_fn = code
            .split("fn paste_text(&mut self")
            .nth(1)
            .expect("fn paste_text");
        let paste_fn = paste_fn.split("\n    fn ").next().unwrap_or(paste_fn);
        assert!(paste_fn.contains("let prod = self.link.prod();"));
        assert!(paste_fn.contains("check.needs_confirm(prod)"));
        // RC1's count trimmed the trailing newline and so never asked for one line ending in Enter.
        assert!(!code.contains("trim_end_matches(['\\n', '\\r']).lines().count()"));
    }

    fn break_strategy() -> impl Strategy<Value = &'static str> {
        prop::sample::select(BREAKS.to_vec())
    }

    fn plain_text() -> impl Strategy<Value = String> {
        // Printable text without any break or hidden character.
        "[a-zA-Z0-9 ./_|;&$-]{0,40}"
    }

    proptest! {
        /// Any text that contains a line break, in any position and of any kind, asks on PROD.
        #[test]
        fn any_break_anywhere_asks_on_prod(
            before in plain_text(),
            b in break_strategy(),
            after in plain_text(),
        ) {
            let text = format!("{before}{b}{after}");
            prop_assert!(check(&text).needs_confirm(true), "{:?}", text);
        }

        /// Two non-empty commands separated by any break ask everywhere.
        #[test]
        fn two_commands_ask_everywhere(
            a in "[a-z]{1,10}",
            b in break_strategy(),
            c in "[a-z]{1,10}",
            tail in prop::option::of(break_strategy()),
        ) {
            let text = format!("{a}{b}{c}{}", tail.unwrap_or(""));
            let r = check(&text);
            prop_assert_eq!(r.lines, 2);
            prop_assert!(r.needs_confirm(false));
            prop_assert!(r.needs_confirm(true));
        }

        /// Text without breaks or hidden characters never asks, PROD or not.
        #[test]
        fn plain_text_never_asks(t in plain_text()) {
            let r = check(&t);
            prop_assert_eq!(r.breaks, 0);
            prop_assert!(!r.needs_confirm(true));
        }

        /// Whatever the input, the counts are consistent and nothing panics.
        #[test]
        fn never_panics_and_counts_agree(t in any::<String>()) {
            let r = check(&t);
            prop_assert!(r.lines <= r.breaks + 1);
            prop_assert_eq!(r.breaks > 0, t.chars().any(is_break));
            if r.breaks > 0 {
                prop_assert!(r.needs_confirm(true));
            }
        }
    }
}
