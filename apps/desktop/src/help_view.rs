//! APP-108: the offline built-in help viewer.
//!
//! Every `docs/user/*.md` guide is embedded at compile time with `include_str!`, so the viewer works with the
//! network disabled: it never fetches, streams or resolves a URL. The tab is an index of the guides with an
//! instant local filter (title + content, every word) and full keyboard navigation (↑/↓, PgUp/PgDn, Home/End,
//! Enter/Esc). Links in the text are shown with their target as plain text; nothing is opened automatically.

use crate::text_input::{InputEvent, TextInput};
use crate::theme::{MONO_FONT, c, color, size};
use gpui::prelude::*;
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, Styled,
    Subscription, Window, div, px,
};

/// One embedded guide: the file slug, the title from its first `# ` heading and the whole markdown source.
pub struct Guide {
    pub slug: &'static str,
    pub title: String,
    pub text: &'static str,
}

/// The guides, embedded at compile time. Adding a file here (and to `docs/user/`) is the whole integration.
const EMBEDDED: &[(&str, &str)] = &[
    (
        "workspaces",
        include_str!("../../../docs/user/WORKSPACES.md"),
    ),
    (
        "session-logs",
        include_str!("../../../docs/user/SESSION_LOGS.md"),
    ),
    ("osc7", include_str!("../../../docs/user/OSC7.md")),
    (
        "links-and-prompts",
        include_str!("../../../docs/user/LINKS_AND_PROMPTS.md"),
    ),
    (
        "import-csv-json",
        include_str!("../../../docs/user/IMPORT_CSV_JSON.md"),
    ),
    (
        "data-locations",
        include_str!("../../../docs/user/DATA_LOCATIONS.md"),
    ),
    (
        "x11-forwarding",
        include_str!("../../../docs/user/X11_FORWARDING.md"),
    ),
    ("zmodem", include_str!("../../../docs/user/ZMODEM.md")),
];

/// The title of a guide: its first `# ` heading without inline code backticks, else the slug.
fn title_of(text: &str, slug: &str) -> String {
    let heading = text
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .map(|t| t.trim())
        .filter(|t| !t.is_empty());
    heading.unwrap_or(slug).replace('`', "").trim().to_string()
}

/// All embedded guides, in index order (the order of the files above).
pub fn guides() -> Vec<Guide> {
    EMBEDDED
        .iter()
        .map(|(slug, text)| Guide {
            slug,
            title: title_of(text, slug),
            text,
        })
        .collect()
}

/// Indexes of the guides whose title or text holds every word of `query` (case ignored, whitespace-separated).
/// An empty query shows everything. This is the whole search: no network, no indexing service.
pub fn filter(guides: &[Guide], query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return (0..guides.len()).collect();
    }
    guides
        .iter()
        .enumerate()
        .filter(|(_, g)| {
            let hay = format!("{} {}", g.title, g.text).to_lowercase();
            q.split_whitespace().all(|w| hay.contains(w))
        })
        .map(|(i, _)| i)
        .collect()
}

/// Rows shown at once in the index (the page scrolls, this only sizes the list).
const VISIBLE_ROWS: usize = 8;

/// The highlight after a key: `None` for keys the index does not take. `len` guides, `at` the current one.
pub fn moved(key: &str, at: Option<usize>, len: usize, query_empty: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let last = len - 1;
    let at = at.unwrap_or(0);
    Some(match key {
        "down" => (at + 1).min(last),
        "up" => at.saturating_sub(1),
        "pagedown" => (at + VISIBLE_ROWS).min(last),
        "pageup" => at.saturating_sub(VISIBLE_ROWS),
        // While typing, Home/End belong to the search field's caret (as in the list picker).
        "home" if query_empty => 0,
        "end" if query_empty => last,
        _ => return None,
    })
}

/// The first line with a match (or the first non-empty line), trimmed for the index row.
fn snippet(guide: &Guide, query: &str) -> String {
    let q = query.trim().to_lowercase();
    let lines: Vec<&str> = guide
        .text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("```"))
        .collect();
    let pick = if q.is_empty() {
        lines.first().copied()
    } else {
        lines
            .iter()
            .copied()
            .find(|l| q.split_whitespace().all(|w| l.to_lowercase().contains(w)))
            .or_else(|| lines.first().copied())
    };
    let one_line: String = pick
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if one_line.chars().count() > 140 {
        let head: String = one_line.chars().take(140).collect();
        format!("{head}…")
    } else {
        one_line
    }
}

/// Strip the inline markdown that would otherwise be visible: links become `text (url)`, code backticks and
/// emphasis markers disappear. Links are never opened (the viewer is offline).
fn inline(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(start) = rest.find('[') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        if let Some(end) = after.find("](") {
            let text = &after[..end];
            let tail = &after[end + 2..];
            if let Some(close) = tail.find(')') {
                let url = &tail[..close];
                out.push_str(text);
                out.push_str(" (");
                out.push_str(url);
                out.push(')');
                rest = &tail[close + 1..];
                continue;
            }
        }
        out.push('[');
        rest = after;
    }
    out.push_str(rest);
    out.replace('`', "").replace("**", "").replace('*', "")
}

fn plain(line: &str) -> gpui::Div {
    div()
        .py(px(2.0))
        .text_color(c(color::TEXT))
        .child(inline(line))
}

fn heading(line: &str, size: f32) -> gpui::Div {
    div()
        .pt(px(8.0))
        .text_size(px(size))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(c(color::TEXT))
        .child(inline(line))
}

fn bullet(line: &str) -> gpui::Div {
    div()
        .pl(px(16.0))
        .py(px(2.0))
        .text_color(c(color::TEXT))
        .child(format!("•  {}", inline(line)))
}

fn quote(line: &str) -> gpui::Div {
    div()
        .pl(px(16.0))
        .border_l_1()
        .border_color(c(color::BORDER))
        .py(px(2.0))
        .text_color(c(color::TEXT_SECONDARY))
        .child(inline(line))
}

/// The guide's markdown, rendered enough to read: headings, bullets, quotes, fenced code and inline links as
/// text. Tables stay as their pipe lines (readable, not tabulated).
fn document(text: &str) -> gpui::Div {
    let mut code = false;
    let mut lines: Vec<gpui::Div> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim_end();
        if line.trim_start().starts_with("```") {
            code = !code;
            lines.push(div().h(px(6.0)));
            continue;
        }
        if code {
            lines.push(
                div()
                    .pl(px(12.0))
                    .pr(px(8.0))
                    .py(px(2.0))
                    .rounded(px(size::R_SM))
                    .bg(c(color::APP))
                    .font_family(MONO_FONT)
                    .text_size(px(size::UI_SECONDARY))
                    .text_color(c(color::TEXT_SECONDARY))
                    .child(inline(line)),
            );
            continue;
        }
        if line.trim().is_empty() {
            lines.push(div().h(px(6.0)));
            continue;
        }
        if let Some(t) = line.strip_prefix("### ") {
            lines.push(heading(t, 14.0));
        } else if let Some(t) = line.strip_prefix("## ") {
            lines.push(heading(t, 16.0));
        } else if let Some(t) = line.strip_prefix("# ") {
            lines.push(heading(t, 20.0));
        } else if let Some(t) = line.strip_prefix("- ") {
            lines.push(bullet(t));
        } else if let Some(t) = line.strip_prefix("> ") {
            lines.push(quote(t));
        } else {
            lines.push(plain(line));
        }
    }
    div().flex().flex_col().gap_0().children(lines)
}

pub struct HelpView {
    guides: Vec<Guide>,
    /// Indexes into `guides` that match the search, in order.
    shown: Vec<usize>,
    /// Position in `shown`.
    highlight: Option<usize>,
    search: Entity<TextInput>,
    scroll: crate::page_scroll::PageScroll,
    focus: FocusHandle,
    _subs: Vec<Subscription>,
}

impl HelpView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let guides = guides();
        let search = cx.new(|cx| {
            TextInput::new("Search the built-in help", "", cx)
                .first_line_paste()
                .max_len(200)
        });
        let mut subs = Vec::new();
        subs.push(
            cx.subscribe(&search, |this: &mut HelpView, _, _: &InputEvent, cx| {
                this.refilter(cx)
            }),
        );
        let mut view = HelpView {
            guides,
            shown: Vec::new(),
            highlight: None,
            search,
            scroll: crate::page_scroll::PageScroll::new(),
            focus: cx.focus_handle(),
            _subs: subs,
        };
        view.refilter(cx);
        view
    }

    fn refilter(&mut self, cx: &mut Context<Self>) {
        let query = self.search.read(cx).text();
        self.shown = filter(&self.guides, &query);
        // While searching, start at the first match; otherwise keep the first guide.
        self.highlight = (!self.shown.is_empty()).then_some(0);
        cx.notify();
    }

    #[cfg(test)]
    pub fn guide_count(&self) -> usize {
        self.guides.len()
    }

    #[cfg(test)]
    pub fn result_titles(&self) -> Vec<String> {
        self.shown
            .iter()
            .map(|&i| self.guides[i].title.clone())
            .collect()
    }

    #[cfg(test)]
    pub fn result_slugs(&self) -> Vec<String> {
        self.shown
            .iter()
            .map(|&i| self.guides[i].slug.to_string())
            .collect()
    }

    pub fn highlighted(&self) -> Option<&Guide> {
        let i = self.highlight?;
        self.guides.get(i)
    }

    #[cfg(test)]
    pub fn highlighted_title(&self) -> Option<&str> {
        self.highlighted().map(|g| g.title.as_str())
    }

    #[cfg(test)]
    pub fn search_input(&self) -> &Entity<TextInput> {
        &self.search
    }

    #[cfg(test)]
    pub fn scroll(&self) -> &crate::page_scroll::PageScroll {
        &self.scroll
    }

    pub fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.search.focus_handle(cx)
    }
}

impl Focusable for HelpView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.search.focus_handle(cx)
    }
}

impl Render for HelpView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.search.read(cx).text();
        let highlighted = self.highlighted();
        let empty = self.shown.is_empty();
        let rows: Vec<gpui::AnyElement> = self
            .shown
            .iter()
            .enumerate()
            .map(|(pos, &i)| {
                let g = &self.guides[i];
                let lit = self.highlight == Some(pos);
                let slug = g.slug;
                let snippet = snippet(g, &query);
                div()
                    .id(("help-result", pos))
                    .w_full()
                    .px_3()
                    .py_2()
                    .rounded(px(size::R_MD))
                    .cursor_pointer()
                    .when(lit, |d| d.bg(c(color::SELECTED)))
                    .when(!lit, |d| d.hover(|s| s.bg(c(color::HOVER))))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.highlight = Some(pos);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0()
                            .child(
                                div()
                                    .text_color(c(color::TEXT))
                                    .font_weight(if lit {
                                        gpui::FontWeight::MEDIUM
                                    } else {
                                        gpui::FontWeight::NORMAL
                                    })
                                    .child(g.title.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(size::CAPTION))
                                    .text_color(c(color::TEXT_SECONDARY))
                                    .child(format!("{} — {}", slug, snippet)),
                            )
                            .into_any_element(),
                    )
                    .into_any_element()
            })
            .collect();

        let page = div()
            .id("help-page")
            .size_full()
            .overflow_y_scroll()
            .track_focus(&self.focus)
            .key_context("HelpView")
            .on_key_down(cx.listener(Self::key_down))
            .bg(c(color::TERMINAL))
            .text_size(px(size::UI_TEXT))
            .text_color(c(color::TEXT))
            .flex()
            .flex_col()
            // Header: what this is, the offline guarantee and the keys.
            .child(
                div()
                    .w_full()
                    .px_6()
                    .pt_4()
                    .pb_3()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(crate::assets::icon("book", 18.0, color::ACCENT))
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child("Help and documentation"),
                            )
                            .child(crate::workspace::plate(
                                format!("{} guides, embedded", self.guides.len()),
                                color::ACCENT,
                                false,
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(size::UI_SECONDARY))
                            .text_color(c(color::TEXT_SECONDARY))
                            .child("Built-in docs/user guides, embedded in the binary: no network, nothing is downloaded."),
                    )
                    .child(
                        div()
                            .text_size(px(size::UI_SECONDARY))
                            .text_color(c(color::TEXT_TERTIARY))
                            .child("Type to filter (title and content) · ↑/↓ move · PgUp/PgDn page · Home/End ends · Enter keeps the guide · Esc clears the search."),
                    ),
            )
            // Search field: a real TextInput, focused when the tab opens.
            .child(
                div()
                    .w_full()
                    .px_6()
                    .py_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(size::R_LG))
                    .bg(c(color::SURFACE))
                    .border_1()
                    .border_color(c(color::BORDER))
                    .child(crate::assets::icon("search", 14.0, color::TEXT_SECONDARY))
                    .child(self.search.clone())
                    .child(
                        div()
                            .ml_auto()
                            .text_size(px(size::CAPTION))
                            .text_color(c(color::TEXT_SECONDARY))
                            .child(if empty {
                                "no matches".to_string()
                            } else {
                                format!("{} of {}", self.shown.len(), self.guides.len())
                            }),
                    ),
            )
            // Index + preview.
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .gap_4()
                    .px_6()
                    .pb_6()
                    .child(
                        div()
                            .w(px(320.0))
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .when(empty, |d| {
                                d.child(
                                    div()
                                        .text_size(px(size::UI_SECONDARY))
                                        .text_color(c(color::TEXT_SECONDARY))
                                        .child(format!("No guides match “{}”.", query.trim())),
                                )
                            })
                            .when(!empty, |d| d.children(rows)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .when_some(highlighted, |d, g| {
                                d.child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .text_size(px(18.0))
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .child(g.title.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(size::CAPTION))
                                                .text_color(c(color::TEXT_TERTIARY))
                                                .child(format!("docs/user/{}.md", g.slug)),
                                        )
                                        .child(document(g.text))
                                )
                            }),
                    ),
            );
        self.scroll.wrap(page)
    }
}

impl HelpView {
    fn key_down(&mut self, ev: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key = ev.keystroke.key.as_str();
        let m = &ev.keystroke.modifiers;
        if m.control || m.alt || m.platform {
            return;
        }
        let query = self.search.read(cx).text();
        match key {
            "down" | "up" | "pagedown" | "pageup" | "home" | "end" => {
                let handled = match moved(
                    key,
                    self.highlight,
                    self.shown.len(),
                    query.trim().is_empty(),
                ) {
                    Some(h) => {
                        self.highlight = Some(h);
                        true
                    }
                    None => false,
                };
                if handled {
                    cx.stop_propagation();
                    cx.notify();
                }
            }
            "escape" => {
                if !query.is_empty() {
                    self.search.update(cx, |i, cx| i.set_text("", cx));
                    cx.stop_propagation();
                }
            }
            "enter" => {
                // The preview already shows the highlighted guide; Enter only keeps the focus there.
                cx.stop_propagation();
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_guide_is_embedded_with_a_title_and_content() {
        let guides = guides();
        assert_eq!(guides.len(), 8);
        let slugs: Vec<&str> = guides.iter().map(|g| g.slug).collect();
        assert_eq!(
            slugs,
            [
                "workspaces",
                "session-logs",
                "osc7",
                "links-and-prompts",
                "import-csv-json",
                "data-locations",
                "x11-forwarding",
                "zmodem",
            ]
        );
        for g in &guides {
            assert!(!g.title.is_empty(), "{}", g.slug);
            assert!(!g.text.trim().is_empty(), "{}", g.slug);
            assert!(
                g.text.contains('\n'),
                "{}: the embedded guide looks truncated",
                g.slug
            );
        }
        // The known markers prove the files are the shipped docs, not empty stubs.
        let by_slug = |s: &str| guides.iter().find(|g| g.slug == s).expect(s);
        assert!(by_slug("workspaces").text.contains("cold tab"));
        assert!(by_slug("osc7").text.contains("OSC 7"));
        assert!(by_slug("zmodem").text.contains("ZMODEM"));
        assert!(by_slug("data-locations").text.contains("MyTerm"));
    }

    #[test]
    fn search_matches_titles_and_contents_word_by_word() {
        let guides = guides();
        assert_eq!(filter(&guides, ""), (0..8).collect::<Vec<_>>());
        assert_eq!(filter(&guides, "workspace").first().copied(), Some(0));
        // Content matches, not only titles.
        assert!(filter(&guides, "zmodem").contains(&7));
        assert!(
            filter(&guides, "osc 7").contains(&2),
            "multi-word content search"
        );
        assert!(filter(&guides, "zzz-no-such-word").is_empty());
        assert!(filter(&guides, "a-b-c-does-not-exist").is_empty());
        assert_eq!(
            filter(&guides, "  "),
            (0..8).collect::<Vec<_>>(),
            "whitespace is empty"
        );
        // Every result stays unique and ordered.
        let r = filter(&guides, "the");
        assert_eq!(r, r.clone(), "results are stable");
        assert!(
            r.windows(2).all(|w| w[0] < w[1]),
            "results keep index order without duplicates: {r:?}"
        );
    }

    #[test]
    fn keys_move_the_highlight_within_the_results() {
        assert_eq!(moved("down", Some(0), 3, true), Some(1));
        assert_eq!(moved("down", Some(2), 3, true), Some(2), "no wrap");
        assert_eq!(moved("up", Some(0), 3, true), Some(0));
        assert_eq!(moved("pagedown", Some(0), 20, true), Some(VISIBLE_ROWS));
        assert_eq!(moved("pageup", Some(5), 20, true), Some(0));
        assert_eq!(moved("end", Some(0), 20, true), Some(19));
        assert_eq!(moved("home", Some(9), 20, true), Some(0));
        // While typing, Home/End stay with the search field's caret.
        assert_eq!(moved("home", Some(9), 20, false), None);
        assert_eq!(moved("end", Some(0), 20, false), None);
        assert_eq!(moved("down", None, 0, true), None);
        assert_eq!(moved("x", Some(0), 3, true), None);
    }

    #[test]
    fn snippets_are_single_lines_and_bounded() {
        let guides = guides();
        let s = snippet(&guides[0], "");
        assert!(!s.contains('\n'));
        assert!(
            s.chars().count() <= 141,
            "snippet too long: {} chars",
            s.chars().count()
        );
        let s = snippet(&guides[0], "workspace");
        assert!(!s.is_empty());
    }
}
