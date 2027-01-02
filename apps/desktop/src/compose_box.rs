//! The compose box (AUTO-102): a dedicated, explicitly opened editor for multi-line input.
//!
//! The box never receives keystrokes for a session: it only builds a draft, and the draft is sent to the pane
//! through the paste guard (this file's plan) or another paced paste path. Nothing here is part of the terminal's
//! keystroke path, and the draft is never written to the session log or the clipboard of the host.

use crate::paste_guard;

/// Where the draft goes. `Active` is the focused pane, `All` every pane of the tab, `Broadcast` the panes that
/// receive multi-input (when the scope is off, every pane receives, as in the terminal itself).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ComposeTarget {
    Active,
    All,
    Broadcast,
}

/// What the compose box decided for the current draft and scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ComposePlan {
    /// Panes the draft will be written to (0: nothing to send to).
    pub destinations: usize,
    /// How many of those panes are PROD.
    pub prod: usize,
    /// Whether sending needs the explicit confirm step (paste guard, or a PROD break).
    pub asks: bool,
    /// Why it asks, shown on the card; `None` when it goes straight through.
    pub reason: Option<&'static str>,
}

/// Decides the plan for `text` sent to `destinations` panes, `prod` of which are PROD.
///
/// The paste guard is the single rule: multi-line or hidden characters ask everywhere, and any break asks on PROD.
/// A PROD destination also asks for a trailing newline, because the shell may run it.
pub(crate) fn compose_plan(text: &str, destinations: usize, prod: usize) -> ComposePlan {
    let check = paste_guard::check(text);
    let asks = check.needs_confirm(prod > 0);
    let reason = if asks {
        if prod > 0 && check.breaks > 0 {
            Some("PROD")
        } else if check.hidden > 0 {
            Some("hidden characters")
        } else {
            Some("more than one line")
        }
    } else {
        None
    };
    ComposePlan {
        destinations,
        prod,
        asks,
        reason,
    }
}

/// The open compose box: a draft, a caret and the last plan for its scope. It is a plain editor owned by the
/// window (never a terminal), so keystrokes can't reach a PTY and the text is only written by the send path.
#[derive(Clone)]
pub(crate) struct ComposeBox {
    /// The pane the box was opened on; the draft is kept for it when the box closes.
    pub(crate) owner: gpui::EntityId,
    pub(crate) target: ComposeTarget,
    focus: Option<gpui::FocusHandle>,
    draft: String,
    caret: usize,
    all: bool,
    pub(crate) destinations: usize,
    pub(crate) prod: usize,
    pub(crate) asks: bool,
    pub(crate) reason: Option<&'static str>,
}

impl ComposeBox {
    pub(crate) fn new(
        target: ComposeTarget,
        owner: gpui::EntityId,
        draft: String,
        focus: Option<gpui::FocusHandle>,
    ) -> Self {
        let caret = draft.len();
        let mut editor = Self {
            owner,
            target,
            focus,
            draft,
            caret,
            all: false,
            destinations: 0,
            prod: 0,
            asks: false,
            reason: None,
        };
        editor.replan(1, 0);
        editor
    }

    pub(crate) fn focus(&self) -> Option<&gpui::FocusHandle> {
        self.focus.as_ref()
    }

    pub(crate) fn draft(&self) -> &str {
        &self.draft
    }

    pub(crate) fn target(&self) -> ComposeTarget {
        self.target
    }

    /// Recomputes the destination count and the guard plan. `prod` is how many of those destinations are PROD.
    pub(crate) fn replan(&mut self, destinations: usize, prod: usize) {
        let plan = compose_plan(&self.draft, destinations, prod);
        self.destinations = plan.destinations;
        self.prod = plan.prod;
        self.asks = plan.asks;
        self.reason = plan.reason;
    }

    fn take_all(&mut self) -> bool {
        if self.all && !self.draft.is_empty() {
            self.draft.clear();
            self.caret = 0;
            self.all = false;
            true
        } else {
            self.all = false;
            false
        }
    }

    /// Inserts text (including line breaks; the guard decides what may be sent). A selection is replaced first.
    pub(crate) fn insert(&mut self, text: &str) {
        self.take_all();
        let clean: String = text
            .chars()
            .filter(|ch| !ch.is_control() || *ch == '\n')
            .collect();
        self.draft.insert_str(self.caret, &clean);
        self.caret += clean.len();
    }

    pub(crate) fn backspace(&mut self) {
        if self.take_all() {
            return;
        }
        if self.caret == 0 {
            return;
        }
        let prev = self.draft[..self.caret]
            .chars()
            .next_back()
            .map_or(0, |ch| self.caret - ch.len_utf8());
        self.draft.replace_range(prev..self.caret, "");
        self.caret = prev;
    }

    pub(crate) fn delete(&mut self) {
        if self.take_all() {
            return;
        }
        let Some(len) = self.draft[self.caret..]
            .chars()
            .next()
            .map(|ch| ch.len_utf8())
        else {
            return;
        };
        self.draft.replace_range(self.caret..self.caret + len, "");
    }

    fn line_start(&self, at: usize) -> usize {
        self.draft[..at].rfind('\n').map_or(0, |i| i + 1)
    }

    fn line_end(&self, at: usize) -> usize {
        self.draft[at..]
            .find('\n')
            .map_or(self.draft.len(), |i| at + i)
    }

    pub(crate) fn move_left(&mut self) {
        if self.all {
            self.caret = 0;
            self.all = false;
            return;
        }
        if self.caret > 0 {
            self.caret -= self.draft[..self.caret]
                .chars()
                .next_back()
                .map_or(1, |ch| ch.len_utf8());
        }
    }

    pub(crate) fn move_right(&mut self) {
        if self.all {
            self.caret = self.draft.len();
            self.all = false;
            return;
        }
        let Some(len) = self.draft[self.caret..]
            .chars()
            .next()
            .map(|ch| ch.len_utf8())
        else {
            return;
        };
        self.caret += len;
    }

    pub(crate) fn move_home(&mut self) {
        if self.all {
            self.caret = 0;
            self.all = false;
            return;
        }
        self.caret = self.line_start(self.caret);
    }

    pub(crate) fn move_end(&mut self) {
        if self.all {
            self.caret = self.draft.len();
            self.all = false;
            return;
        }
        self.caret = self.line_end(self.caret);
    }

    /// Up/Down keep the visual column and stop at the first/last line.
    pub(crate) fn move_vertical(&mut self, down: bool) {
        if self.all {
            self.caret = if down { self.draft.len() } else { 0 };
            self.all = false;
            return;
        }
        let start = self.line_start(self.caret);
        let column = self.caret - start;
        let lines: Vec<usize> = std::iter::once(0)
            .chain(self.draft.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        let Some(line) = lines.iter().position(|&s| s == start) else {
            return;
        };
        let target_line = if down {
            line + 1
        } else {
            match line.checked_sub(1) {
                Some(i) => i,
                None => return,
            }
        };
        let Some(&target) = lines.get(target_line) else {
            return;
        };
        let end = self.line_end(target);
        self.caret = (target + column).min(end);
    }

    pub(crate) fn select_all(&mut self) {
        self.all = !self.draft.is_empty();
        self.caret = self.draft.len();
    }

    /// The selected text, if any (copy/cut). `None` when nothing is selected.
    pub(crate) fn take_selection(&mut self, cut: bool) -> Option<String> {
        if !self.all {
            return None;
        }
        let text = self.draft.clone();
        if cut {
            self.draft.clear();
            self.caret = 0;
        }
        self.all = false;
        Some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_plain_line_goes_through() {
        let p = compose_plan("hostname", 2, 0);
        assert_eq!(p.destinations, 2);
        assert_eq!(p.prod, 0);
        assert!(!p.asks);
        assert_eq!(p.reason, None);
    }

    #[test]
    fn a_multi_line_draft_asks_everywhere() {
        let p = compose_plan("a\nb", 3, 0);
        assert!(p.asks);
        assert_eq!(p.reason, Some("more than one line"));
    }

    #[test]
    fn a_prod_break_asks_and_names_prod() {
        let p = compose_plan("rm -rf /tmp/x\n", 1, 1);
        assert!(p.asks);
        assert_eq!(p.reason, Some("PROD"));
    }

    #[test]
    fn hidden_characters_ask_even_on_one_line() {
        let p = compose_plan("echo a\u{200B}b", 1, 0);
        assert!(p.asks);
        assert_eq!(p.reason, Some("hidden characters"));
    }

    #[test]
    fn a_prod_single_line_without_a_break_never_asks() {
        let p = compose_plan("hostname", 1, 1);
        assert!(!p.asks);
    }

    #[test]
    fn an_empty_draft_has_no_destination_and_never_asks() {
        let p = compose_plan("", 0, 0);
        assert_eq!(p.destinations, 0);
        assert!(!p.asks);
    }

    /// The compose plan agrees with the terminal paste guard for every string: it never asks where the guard
    /// would not, and it never sends where the guard would. (PROD is represented by any destination being PROD.)
    #[test]
    fn the_plan_agrees_with_the_guard() {
        for text in ["ls", "ls\n", "ls -la\npwd\n", "a\r\nb", "x\u{0B}y", "plain"] {
            for prod in [false, true] {
                let check = paste_guard::check(text);
                let p = compose_plan(text, 1, usize::from(prod));
                assert_eq!(p.asks, check.needs_confirm(prod), "{text:?} PROD={prod}");
            }
        }
    }

    #[test]
    fn editing_inserts_and_moves_over_lines() {
        let mut b = ComposeBox::new(
            ComposeTarget::Active,
            gpui::EntityId::from(0u64),
            "one\ntwo".into(),
            None,
        );
        assert_eq!(b.draft(), "one\ntwo");
        b.move_end();
        b.insert("\nthree");
        assert_eq!(b.draft(), "one\ntwo\nthree");
        b.move_home();
        b.backspace();
        assert_eq!(b.draft(), "one\ntwothree");
    }

    #[test]
    fn select_all_replaces_whole_draft() {
        let mut b = ComposeBox::new(
            ComposeTarget::All,
            gpui::EntityId::from(0u64),
            "abc".into(),
            None,
        );
        b.select_all();
        assert_eq!(b.take_selection(true), Some("abc".into()));
        assert_eq!(b.draft(), "");
        b.insert("x\ny");
        assert_eq!(b.draft(), "x\ny");
    }

    #[test]
    fn replan_uses_the_new_scope() {
        let mut b = ComposeBox::new(
            ComposeTarget::Active,
            gpui::EntityId::from(0u64),
            "a\nb".into(),
            None,
        );
        assert!(b.asks);
        b.replan(2, 0);
        assert!(b.asks, "multi-line asks on two plain destinations too");
        assert_eq!(b.destinations, 2);
        assert_eq!(b.reason, Some("more than one line"));
        b.replan(1, 1);
        assert!(b.asks);
        assert_eq!(b.reason, Some("PROD"));
    }
}
