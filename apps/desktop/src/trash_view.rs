//! SESS-119: the "Recently deleted" tab (bounded local trash with one-click restore).
//!
//! The trash itself lives in `myterm-trash`; the stores (`sessions::Store::restore_deleted`,
//! `TunnelStore::restore_deleted`) put an object back with its UUID. This view only lists the entries newest first,
//! filters them and calls back into the workspace for a one-click restore by UUID. The pure [`TrashModel`] is
//! tested without a window.

use crate::assets::icon;
use crate::page_scroll::PageScroll;
use crate::text_input::{InputEvent, TextInput};
use crate::theme::{self, c, color, size};
use crate::workspace::{Workspace, plate};
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, FontWeight, Render, Subscription, Window, div,
    prelude::*, px,
};
use myterm_trash::{Entry, Kind};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Reads the trash file (sessions and tunnels share one `trash.json` beside the stores).
pub type Loader = Rc<dyn Fn(&App) -> Vec<Entry>>;
/// Restores one object by UUID through the workspace (so the sidebar/tunnels tab follow at once).
pub type Restorer = Rc<dyn Fn(&str, &mut App) -> Result<String, String>>;

/// One row of the list: what was deleted, where it lived and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    /// The folder path it lived in, joined with " / ", or "Root".
    pub place: String,
    /// Deletion time as Unix seconds (UTC).
    pub deleted_at: u64,
}

impl Row {
    pub fn from_entry(e: &Entry) -> Row {
        let place = match e.parent.as_deref() {
            Some(p) if !p.is_empty() => p.join(" / "),
            _ => "Root".to_string(),
        };
        Row {
            id: e.id.clone(),
            kind: e.kind,
            name: e.name.clone(),
            place,
            deleted_at: e.deleted_at,
        }
    }

    pub fn kind_label(&self) -> &'static str {
        self.kind.label()
    }

    /// Case-insensitive match over name, kind, place and UUID.
    pub fn matches(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        let hay = format!(
            "{} {} {} {}",
            self.name,
            self.kind.label(),
            self.place,
            self.id
        )
        .to_lowercase();
        q.split_whitespace().all(|w| hay.contains(w))
    }

    pub fn age(&self, now: u64) -> String {
        relative_age(now, self.deleted_at)
    }
}

/// A short human age for a deletion timestamp.
pub fn relative_age(now: u64, deleted_at: u64) -> String {
    let secs = now.saturating_sub(deleted_at);
    if secs < 60 {
        "just now".to_string()
    } else if secs < 3_600 {
        format!("{} min ago", secs / 60)
    } else if secs < 86_400 {
        format!("{} h ago", secs / 3_600)
    } else {
        format!("{} day(s) ago", secs / 86_400)
    }
}

/// Rows from trash entries (the trash already returns them newest first).
pub fn rows_from_entries(entries: &[Entry]) -> Vec<Row> {
    entries.iter().map(Row::from_entry).collect()
}

/// The list state: all rows, the filter and the last notice. No GPUI types, so it is unit-tested directly.
#[derive(Debug, Default)]
pub struct TrashModel {
    pub rows: Vec<Row>,
    pub query: String,
    pub notice: Option<String>,
}

impl TrashModel {
    pub fn new(entries: &[Entry]) -> TrashModel {
        TrashModel {
            rows: rows_from_entries(entries),
            query: String::new(),
            notice: None,
        }
    }

    /// Reloads the rows from current trash entries, keeping the filter and notice.
    pub fn refresh(&mut self, entries: &[Entry]) {
        self.rows = rows_from_entries(entries);
    }

    /// The rows that match the current filter, newest first.
    pub fn visible(&self) -> Vec<Row> {
        self.rows
            .iter()
            .filter(|r| r.matches(&self.query))
            .cloned()
            .collect()
    }

    /// A restore succeeded: set the notice (the caller reloads the rows from the trash).
    pub fn restored(&mut self, msg: String) {
        self.notice = Some(msg);
    }

    /// A restore failed: keep the rows and show why.
    pub fn failed(&mut self, msg: String) {
        self.notice = Some(msg);
    }
}

/// Path of the shared trash file (`trash.json` beside `sessions.toml`, or in the demo profile).
pub fn trash_path() -> Option<std::path::PathBuf> {
    if std::env::var_os("myterm_DEMO").is_some() {
        return Some(
            std::env::temp_dir()
                .join(format!("MyTerm-demo-{}", std::process::id()))
                .join("trash.json"),
        );
    }
    myterm_sessions::data_dir().map(|d| d.join("trash.json"))
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn kind_colour(kind: Kind) -> u32 {
    match kind {
        Kind::Session => color::ACCENT,
        Kind::Folder => color::FOLDER,
        Kind::Template => color::TEXT_SECONDARY,
        Kind::Tunnel => color::ENV_BLUE,
    }
}

pub struct TrashView {
    /// The page's scroll position and scrollbar (BUG-110).
    pub(crate) scroll: PageScroll,
    model: TrashModel,
    search: Entity<TextInput>,
    loader: Loader,
    restorer: Restorer,
    focus: FocusHandle,
    _sub: Option<Subscription>,
}

impl Focusable for TrashView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl TrashView {
    pub fn new(loader: Loader, restorer: Restorer, cx: &mut Context<Self>) -> TrashView {
        let entries = loader(cx);
        let search = cx.new(|cx| {
            TextInput::new("Filter by name, kind or folder", "", cx)
                .first_line_paste()
                .max_len(120)
        });
        let sub = cx.subscribe(&search, |this: &mut TrashView, _, _: &InputEvent, cx| {
            this.model.query = this.search.read(cx).text();
            cx.notify();
        });
        TrashView {
            scroll: PageScroll::new(),
            model: TrashModel::new(&entries),
            search,
            loader,
            restorer,
            focus: cx.focus_handle(),
            _sub: Some(sub),
        }
    }

    /// Re-reads the trash (the tab was already open when opened again).
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.reload(cx);
        cx.notify();
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let entries = (self.loader)(cx);
        self.model.refresh(&entries);
    }

    fn restore(&mut self, id: String, cx: &mut Context<Self>) {
        match (self.restorer)(&id, cx) {
            Ok(msg) => {
                self.reload(cx);
                self.model.restored(msg);
            }
            Err(e) => {
                self.reload(cx);
                self.model.failed(e);
            }
        }
        cx.notify();
    }
}

impl Render for TrashView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = now_unix();
        let visible = self.model.visible();
        let mut body = div().flex_1().flex().flex_col().gap_3();
        if let Some(n) = &self.model.notice {
            body = body.child(
                div()
                    .px_3()
                    .py_2()
                    .rounded(px(6.0))
                    .bg(c(color::SURFACE))
                    .text_color(c(color::TEXT_SECONDARY))
                    .child(n.clone()),
            );
        }
        if visible.is_empty() {
            let empty_text = if self.model.rows.is_empty() {
                "Deleted sessions, folders and tunnels stay here for 30 days (up to 200 items). Restore one with a click."
            } else {
                "No deleted item matches this filter."
            };
            body = body.child(Workspace::empty_state(
                "trash",
                "Nothing deleted recently",
                empty_text,
                Workspace::button("trash-refresh-empty", "refresh", "Refresh", true).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.reload(cx);
                        cx.notify();
                    }),
                ),
            ));
        } else {
            let mut list = div()
                .flex()
                .flex_col()
                .rounded(px(8.0))
                .border_1()
                .border_color(c(color::SEPARATOR))
                .overflow_hidden();
            for (i, row) in visible.iter().enumerate() {
                let id = row.id.clone();
                let kind = row.kind;
                list = list.child(
                    div()
                        .id(("trash-row", i))
                        .px_3()
                        .py_2()
                        .flex()
                        .items_center()
                        .gap_3()
                        .bg(c(color::SURFACE))
                        .when(i > 0, |d| d.border_t_1().border_color(c(color::SEPARATOR)))
                        .child(plate(
                            row.kind_label().to_uppercase(),
                            kind_colour(kind),
                            false,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(div().text_color(c(color::TEXT)).child(row.name.clone()))
                                .child(
                                    div()
                                        .font_family(theme::MONO_FONT)
                                        .text_size(px(size::CAPTION))
                                        .text_color(c(color::TEXT_TERTIARY))
                                        .child(format!(
                                            "{} · {} · {}",
                                            row.place,
                                            row.age(now),
                                            row.id
                                        )),
                                ),
                        )
                        .child(
                            Workspace::button("trash-restore", "refresh", "Restore", true)
                                .id(("restore", i))
                                .h(px(28.0))
                                .on_click(
                                    cx.listener(move |this, _, _, cx| this.restore(id.clone(), cx)),
                                ),
                        ),
                );
            }
            body = body.child(list);
        }
        let page = div()
            .id("trash-page")
            .track_focus(&self.focus)
            .size_full()
            .overflow_y_scroll()
            .bg(c(color::TERMINAL))
            .text_size(px(size::UI_TEXT))
            .text_color(c(color::TEXT))
            .flex()
            .justify_center()
            .items_start()
            .child(
                div()
                    .w_full()
                    .max_w(px(size::TOOL_PAGE))
                    .px_6()
                    .py_6()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_size(px(20.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(c(color::TEXT))
                                            .child("Recently deleted"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(size::UI_SECONDARY))
                                            .text_color(c(color::TEXT_TERTIARY))
                                            .child("Restore a deleted session, folder or tunnel with its original ID and folder."),
                                    ),
                            )
                            .child(
                                Workspace::button("trash-refresh", "refresh", "Refresh", false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.reload(cx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .py_2()
                            .rounded(px(size::R_LG))
                            .bg(c(color::SURFACE))
                            .border_1()
                            .border_color(c(color::BORDER))
                            .child(icon("search", 14.0, color::TEXT_SECONDARY))
                            .child(self.search.clone())
                            .child(
                                div()
                                    .ml_auto()
                                    .text_size(px(size::CAPTION))
                                    .text_color(c(color::TEXT_SECONDARY))
                                    .child(format!("{} of {}", visible.len(), self.model.rows.len())),
                            ),
                    )
                    .child(body),
            );
        self.scroll.wrap(page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, kind: Kind, name: &str, parent: Option<&[&str]>, at: u64) -> Entry {
        Entry {
            id: id.to_string(),
            kind,
            name: name.to_string(),
            deleted_at: at,
            parent: parent.map(|p| p.iter().map(|s| s.to_string()).collect()),
            children: Vec::new(),
            payload: serde_json::json!({}),
        }
    }

    #[test]
    fn rows_keep_order_and_show_place_and_kind() {
        let entries = vec![
            entry("b", Kind::Tunnel, "Bastion", Some(&["Prod"]), 200),
            entry("a", Kind::Session, "Core router", None, 100),
            entry("f", Kind::Folder, "Lab", Some(&["Servers", "EU"]), 50),
        ];
        let model = TrashModel::new(&entries);
        assert_eq!(model.rows.len(), 3);
        assert_eq!(model.rows[0].id, "b");
        assert_eq!(model.rows[0].kind_label(), "tunnel");
        assert_eq!(model.rows[0].place, "Prod");
        assert_eq!(model.rows[1].place, "Root");
        assert_eq!(model.rows[2].place, "Servers / EU");
    }

    #[test]
    fn filter_matches_name_kind_place_and_uuid() {
        let entries = vec![
            entry("s-1", Kind::Session, "Core router", Some(&["Prod"]), 10),
            entry("t-1", Kind::Tunnel, "Bastion", Some(&["Lab"]), 20),
        ];
        let mut model = TrashModel::new(&entries);
        model.query = "bastion".into();
        assert_eq!(model.visible().len(), 1);
        assert_eq!(model.visible()[0].id, "t-1");
        model.query = "PROD".into();
        assert_eq!(model.visible()[0].id, "s-1");
        model.query = "tunnel".into();
        assert_eq!(model.visible().len(), 1);
        model.query = "s-1".into();
        assert_eq!(model.visible()[0].name, "Core router");
        model.query = "nothing".into();
        assert!(model.visible().is_empty());
        model.query = "  ".into();
        assert_eq!(model.visible().len(), 2);
    }

    #[test]
    fn refresh_drops_restored_entries_and_keeps_notice() {
        let entries = vec![
            entry("a", Kind::Session, "A", None, 10),
            entry("b", Kind::Tunnel, "B", None, 20),
        ];
        let mut model = TrashModel::new(&entries);
        assert_eq!(model.rows.len(), 2);
        model.restored("Restored “B”.".into());
        model.refresh(&entries[..1]);
        assert_eq!(model.rows.len(), 1);
        assert_eq!(model.rows[0].id, "a");
        assert_eq!(model.notice.as_deref(), Some("Restored “B”."));
        model.failed("Couldn't restore".into());
        assert_eq!(model.notice.as_deref(), Some("Couldn't restore"));
    }

    #[test]
    fn relative_age_reads_in_short_units() {
        assert_eq!(relative_age(1_000, 1_000), "just now");
        assert_eq!(relative_age(1_000, 999), "just now");
        assert_eq!(relative_age(1_000, 760), "4 min ago");
        assert_eq!(relative_age(10_000, 10_000 - 7_200), "2 h ago");
        assert_eq!(relative_age(10 * 86_400, 0), "10 day(s) ago");
    }
}
