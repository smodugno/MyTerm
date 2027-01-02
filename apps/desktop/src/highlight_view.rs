//! HL-001: the graphical keyword-highlighting rules editor.
//!
//! The rules model lives in `myterm-highlight` (`RulesEditor`, `RuleSpec`, `Rule::new`). This view edits the app
//! default rules file (`highlight.rules` in the config folder) or a folder's own rules file, validates every line
//! live, previews a sample line with the terminal's role colours, and saves the text so the terminal's existing
//! rules-file path picks it up. The pure [`EditorState`] is tested without a window.

use crate::assets::icon;
use crate::page_scroll::PageScroll;
use crate::text_input::{InputEvent, TextInput};
use crate::theme::{self, c, color, size};
use crate::workspace::{Workspace, plate};
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, FontWeight, Render, Subscription, Window, div,
    prelude::*, px,
};
use myterm_highlight::{Role, RulesEditor, role_name};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// The folders the editor can target, from the saved-session store.
pub type FoldersSource = Rc<dyn Fn(&App) -> Vec<Vec<String>>>;
/// The existing rules spec of a folder record (absolute or relative to the config folder).
pub type FolderSpecSource = Rc<dyn Fn(&[String], &App) -> Option<String>>;
/// Persists a folder's rules spec in the session store (`Op::SetFolderRules` + save).
pub type FolderRulesSaver = Rc<dyn Fn(Vec<String>, Option<String>, &mut App) -> Result<(), String>>;

/// What the editor writes to: the app-wide custom rules file, or one folder's rules file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    App,
    Folder(Vec<String>),
}

impl Target {
    /// The stable file name inside the config folder.
    pub fn file_name(&self) -> String {
        match self {
            Target::App => "highlight.rules".to_string(),
            Target::Folder(path) => folder_file_name(path),
        }
    }

    pub fn label(&self) -> String {
        match self {
            Target::App => "App default (highlight.rules)".to_string(),
            Target::Folder(path) => format!("Folder: {}", path.join(" / ")),
        }
    }
}

/// A deterministic, collision-resistant file name for a folder's rules file (relative to the config folder).
pub fn folder_file_name(path: &[String]) -> String {
    let mut slug = String::new();
    for (i, part) in path.iter().enumerate() {
        if i > 0 {
            slug.push('-');
        }
        for ch in part.chars() {
            if ch.is_ascii_alphanumeric() {
                slug.push(ch.to_ascii_lowercase());
            } else if ch.is_whitespace() || ch == '-' || ch == '_' {
                slug.push('-');
            }
        }
    }
    if slug.is_empty() {
        slug.push_str("folder");
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in path.join("/").as_bytes() {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("highlight-folder-{slug}-{:08x}.rules", hash as u32)
}

/// The rules file path for `target` inside `dir` (`spec` is a folder's existing spec, when it has one).
pub fn rules_path(dir: &Path, target: &Target, spec: Option<&str>) -> PathBuf {
    match target {
        Target::App => dir.join("highlight.rules"),
        Target::Folder(_) => match spec {
            Some(s) => {
                let p = PathBuf::from(s);
                if p.is_absolute() { p } else { dir.join(p) }
            }
            None => dir.join(target.file_name()),
        },
    }
}

/// Validation state of one physical line of the rules text (live per-line feedback).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineCheck {
    /// Blank or comment line (kept as-is).
    Text,
    /// A valid rule: role and pattern.
    Rule { role: Role, pattern: String },
    /// An invalid line with the reason.
    Error(String),
}

fn check_line(raw: &str) -> LineCheck {
    let line = raw.trim();
    if line.is_empty() || line.starts_with('#') {
        return LineCheck::Text;
    }
    let Some((role_s, pattern)) = line.split_once(char::is_whitespace) else {
        return LineCheck::Error("expected `role  pattern`".to_string());
    };
    let Some(role) = Role::parse(role_s) else {
        return LineCheck::Error(format!(
            "unknown role `{role_s}` (error, warning, success, address, interface, url, muted)"
        ));
    };
    let pattern = pattern.trim();
    match myterm_highlight::Rule::new(role, pattern) {
        Ok(_) => LineCheck::Rule {
            role,
            pattern: pattern.to_string(),
        },
        Err(e) => LineCheck::Error(e),
    }
}

/// Per-line checks for the whole text (one entry per physical line).
pub fn check_lines(text: &str) -> Vec<LineCheck> {
    text.lines().map(check_line).collect()
}

/// Physical line indexes (0-based) of the valid rules in `text`.
pub fn rule_line_indices(text: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| matches!(check_line(l), LineCheck::Rule { .. }))
        .map(|(i, _)| i)
        .collect()
}

fn join_lines(lines: &[String]) -> String {
    if lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", lines.join("\n"))
    }
}

/// One highlighted token of the sample line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewSpan {
    pub text: String,
    pub role: Role,
}

/// The editor state: target, rules text, add/edit form, sample line and dirty/notice flags. Pure (no GPUI), so the
/// whole editing workflow is unit-tested.
#[derive(Debug, Clone)]
pub struct EditorState {
    pub target: Target,
    pub text: String,
    pub sample: String,
    pub role: Role,
    pub pattern: String,
    /// Rule index (among valid rule lines) being edited, else adding a new rule.
    pub editing: Option<usize>,
    pub dirty: bool,
    pub notice: Option<String>,
}

impl EditorState {
    pub fn new(target: Target, text: String) -> EditorState {
        EditorState {
            target,
            text,
            sample: String::new(),
            role: Role::Error,
            pattern: String::new(),
            editing: None,
            dirty: false,
            notice: None,
        }
    }

    /// Loads the rules text of `target` from `dir` (missing file = empty rules).
    pub fn load(dir: &Path, target: Target, spec: Option<&str>) -> EditorState {
        let path = rules_path(dir, &target, spec);
        let text = std::fs::read_to_string(path).unwrap_or_default();
        EditorState::new(target, text)
    }

    /// Live validation of every line.
    pub fn lines(&self) -> Vec<LineCheck> {
        check_lines(&self.text)
    }

    /// The valid rules, in order.
    pub fn rules(&self) -> Vec<(Role, String)> {
        self.lines()
            .into_iter()
            .filter_map(|l| match l {
                LineCheck::Rule { role, pattern } => Some((role, pattern)),
                _ => None,
            })
            .collect()
    }

    /// Invalid lines with their 1-based line number and reason.
    pub fn errors(&self) -> Vec<(usize, String)> {
        self.lines()
            .into_iter()
            .enumerate()
            .filter_map(|(i, l)| match l {
                LineCheck::Error(e) => Some((i + 1, e)),
                _ => None,
            })
            .collect()
    }

    /// Highlights of the sample line using the valid rules (invalid lines are skipped, never fatal).
    pub fn preview(&self) -> Vec<PreviewSpan> {
        let (editor, _) = RulesEditor::parse("editor", &self.text);
        editor
            .test(&self.sample)
            .into_iter()
            .filter_map(|s| {
                self.sample.get(s.start..s.end).map(|text| PreviewSpan {
                    text: text.to_string(),
                    role: s.role,
                })
            })
            .collect()
    }

    /// Adds a rule, or updates the one being edited, after validating role and pattern. Comments and invalid lines
    /// in the text are kept as they are.
    pub fn submit(&mut self) -> Result<(), String> {
        let pattern = self.pattern.trim().to_string();
        myterm_highlight::Rule::new(self.role, &pattern)?;
        let mut lines: Vec<String> = self.text.lines().map(str::to_string).collect();
        let idxs = rule_line_indices(&self.text);
        let new_line = format!("{} {pattern}", role_name(self.role));
        match self.editing {
            Some(rule) => {
                let line_idx = *idxs.get(rule).ok_or("rule index out of range")?;
                lines[line_idx] = new_line;
                self.editing = None;
            }
            None => lines.push(new_line),
        }
        self.text = join_lines(&lines);
        self.pattern.clear();
        self.dirty = true;
        Ok(())
    }

    /// Starts editing rule `rule_idx` with the rule's current role and pattern in the form.
    pub fn start_edit(&mut self, rule_idx: usize) -> bool {
        let Some((role, pattern)) = self.rules().into_iter().nth(rule_idx) else {
            return false;
        };
        self.role = role;
        self.pattern = pattern;
        self.editing = Some(rule_idx);
        true
    }

    pub fn cancel_edit(&mut self) {
        self.editing = None;
        self.pattern.clear();
    }

    /// Removes rule `rule_idx` (only its line; comments and invalid lines stay).
    pub fn remove_rule(&mut self, rule_idx: usize) {
        let idxs = rule_line_indices(&self.text);
        let Some(&line_idx) = idxs.get(rule_idx) else {
            return;
        };
        let mut lines: Vec<String> = self.text.lines().map(str::to_string).collect();
        lines.remove(line_idx);
        self.text = join_lines(&lines);
        if let Some(editing) = self.editing {
            if editing == rule_idx {
                self.editing = None;
                self.pattern.clear();
            } else if editing > rule_idx {
                self.editing = Some(editing - 1);
            }
        }
        self.dirty = true;
    }

    pub fn set_sample(&mut self, sample: String) {
        self.sample = sample;
    }

    /// Writes the rules text to the target's file under `dir`, keeping valid and invalid lines as written.
    pub fn save_to(&mut self, dir: &Path) -> Result<PathBuf, String> {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let path = dir.join(self.target.file_name());
        myterm_paths::store::write_atomic(&path, self.text.as_bytes(), true)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        self.dirty = false;
        let bad = self.errors().len();
        self.notice = Some(if bad == 0 {
            format!(
                "Saved {} rule(s) to {}.",
                self.rules().len(),
                path.display()
            )
        } else {
            format!(
                "Saved to {} ({} invalid line(s) kept as text).",
                path.display(),
                bad
            )
        });
        Ok(path)
    }
}

pub struct HighlightView {
    /// The page's scroll position and scrollbar (BUG-110).
    pub(crate) scroll: PageScroll,
    state: EditorState,
    folders: FoldersSource,
    folder_spec: FolderSpecSource,
    save_folder: FolderRulesSaver,
    pattern_input: Entity<TextInput>,
    sample_input: Entity<TextInput>,
    focus: FocusHandle,
    _subs: Vec<Subscription>,
}

fn config_dir() -> Option<PathBuf> {
    myterm_paths::config_dir()
}

impl Focusable for HighlightView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl HighlightView {
    pub fn new(
        folders: FoldersSource,
        folder_spec: FolderSpecSource,
        save_folder: FolderRulesSaver,
        cx: &mut Context<Self>,
    ) -> HighlightView {
        let dir = config_dir().unwrap_or_else(std::env::temp_dir);
        let state = EditorState::load(&dir, Target::App, None);
        let pattern_input = cx.new(|cx| {
            TextInput::new("Pattern (regex), e.g. (?i)\\bpanic\\b", "", cx)
                .mono()
                .first_line_paste()
                .max_len(512)
        });
        let sample_input = cx.new(|cx| {
            TextInput::new("Sample line to preview", "", cx)
                .mono()
                .first_line_paste()
                .max_len(512)
        });
        let mut subs = Vec::new();
        subs.push(cx.subscribe(
            &pattern_input,
            |this: &mut HighlightView, _, _: &InputEvent, cx| {
                this.state.pattern = this.pattern_input.read(cx).text();
                cx.notify();
            },
        ));
        subs.push(cx.subscribe(
            &sample_input,
            |this: &mut HighlightView, _, _: &InputEvent, cx| {
                let sample = this.sample_input.read(cx).text();
                this.state.set_sample(sample);
                cx.notify();
            },
        ));
        HighlightView {
            scroll: PageScroll::new(),
            state,
            folders,
            folder_spec,
            save_folder,
            pattern_input,
            sample_input,
            focus: cx.focus_handle(),
            _subs: subs,
        }
    }

    fn load_target(&mut self, target: Target, cx: &mut Context<Self>) {
        let dir = config_dir().unwrap_or_else(std::env::temp_dir);
        let spec = match &target {
            Target::Folder(path) => (self.folder_spec)(path, cx),
            Target::App => None,
        };
        let sample = self.state.sample.clone();
        let mut state = EditorState::load(&dir, target, spec.as_deref());
        state.set_sample(sample.clone());
        self.state = state;
        self.sample_input
            .update(cx, |input, cx| input.set_text(&sample, cx));
        self.pattern_input
            .update(cx, |input, cx| input.set_text("", cx));
        cx.notify();
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        match self.state.submit() {
            Ok(()) => {
                self.pattern_input
                    .update(cx, |input, cx| input.set_text("", cx));
                self.state.notice = Some("Rule applied. Save to write the rules file.".into());
            }
            Err(e) => self.state.notice = Some(format!("Rule refused: {e}")),
        }
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(dir) = config_dir() else {
            self.state.notice = Some("No config folder is available.".into());
            cx.notify();
            return;
        };
        let target = self.state.target.clone();
        match self.state.save_to(&dir) {
            Ok(_) => {
                if let Target::Folder(path) = target {
                    let spec = self.state.target.file_name();
                    if let Err(e) = (self.save_folder)(path, Some(spec), cx) {
                        self.state.notice = Some(format!(
                            "Rules saved, but the folder record couldn't be updated: {e}"
                        ));
                    }
                }
            }
            Err(e) => self.state.notice = Some(e),
        }
        cx.notify();
    }
}

impl Render for HighlightView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let folders = (self.folders)(cx);
        let checks = self.state.lines();
        let preview = self.state.preview();
        let palette = theme::terminal_palette();
        let colours = myterm_highlight::RoleColours::resolve(
            &palette.ansi,
            palette.foreground,
            palette.background,
        );
        let mut target_chips = div().flex().flex_wrap().gap_2();
        {
            let active = self.state.target == Target::App;
            target_chips = target_chips.child(
                Workspace::button_kind(
                    "hl-target-app",
                    "",
                    "App default",
                    if active {
                        crate::workspace::ButtonKind::Primary
                    } else {
                        crate::workspace::ButtonKind::Secondary
                    },
                )
                .h(px(26.0))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.load_target(Target::App, cx);
                })),
            );
        }
        for (i, folder) in folders.iter().enumerate() {
            let target = Target::Folder(folder.clone());
            let active = self.state.target == target;
            let label = folder.join(" / ");
            target_chips = target_chips.child(
                Workspace::button_kind(
                    ("hl-target", i),
                    "",
                    label,
                    if active {
                        crate::workspace::ButtonKind::Primary
                    } else {
                        crate::workspace::ButtonKind::Secondary
                    },
                )
                .h(px(26.0))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.load_target(target.clone(), cx);
                })),
            );
        }

        // Role chips for the add/edit form.
        let mut role_chips = div().flex().flex_wrap().gap_2();
        for role in Role::ALL {
            let on = self.state.role == role;
            role_chips = role_chips.child(
                crate::workspace::focusable(div().id(("hl-role", role as usize)))
                    .h(px(24.0))
                    .px_2()
                    .flex()
                    .items_center()
                    .rounded(px(size::R_MD))
                    .cursor_pointer()
                    .border_1()
                    .border_color(c(if on {
                        color::ACCENT
                    } else {
                        color::SEPARATOR_STRONG
                    }))
                    .when(on, |d| d.bg(c(color::SELECTED)))
                    .text_size(px(size::UI_SECONDARY))
                    .text_color(c(color::TEXT))
                    .child(role_name(role))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.role = role;
                        cx.notify();
                    })),
            );
        }

        // Rule list with live per-line validation.
        let mut rule_idx = 0usize;
        let mut list = div()
            .flex()
            .flex_col()
            .rounded(px(8.0))
            .border_1()
            .border_color(c(color::SEPARATOR))
            .overflow_hidden();
        if checks.is_empty() {
            list = list.child(
                div()
                    .px_3()
                    .py_2()
                    .text_color(c(color::TEXT_TERTIARY))
                    .child("No rules yet. Add one above; built-in sets still apply."),
            );
        }
        for (line_no, check) in checks.iter().enumerate() {
            let row = match check {
                LineCheck::Text => div()
                    .px_3()
                    .py_1()
                    .font_family(theme::MONO_FONT)
                    .text_size(px(size::CAPTION))
                    .text_color(c(color::TEXT_TERTIARY))
                    .child(format!("{:>3}  (comment or blank)", line_no + 1)),
                LineCheck::Rule { role, pattern } => {
                    let idx = rule_idx;
                    rule_idx += 1;
                    div()
                        .px_3()
                        .py_2()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(plate(
                            role_name(*role).to_uppercase(),
                            colour_for_role(*role, &colours),
                            false,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .font_family(theme::MONO_FONT)
                                .text_size(px(size::UI_SECONDARY))
                                .text_color(c(color::TEXT))
                                .child(pattern.clone()),
                        )
                        .child(
                            Workspace::button("hl-edit", "gear", "Edit", false)
                                .id(("hl-edit-rule", idx))
                                .h(px(26.0))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if this.state.start_edit(idx) {
                                        let p = this.state.pattern.clone();
                                        this.pattern_input
                                            .update(cx, |input, cx| input.set_text(&p, cx));
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            Workspace::button("hl-remove", "close", "Remove", false)
                                .id(("hl-remove-rule", idx))
                                .h(px(26.0))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.state.remove_rule(idx);
                                    cx.notify();
                                })),
                        )
                }
                LineCheck::Error(e) => div()
                    .px_3()
                    .py_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon("warning", 14.0, color::ERROR))
                    .child(
                        div()
                            .font_family(theme::MONO_FONT)
                            .text_size(px(size::UI_SECONDARY))
                            .text_color(c(color::ERROR))
                            .child(format!("line {}: {e}", line_no + 1)),
                    ),
            };
            list = list.child(row.bg(c(color::SURFACE)).when(line_no > 0, |d| {
                d.border_t_1().border_color(c(color::SEPARATOR))
            }));
        }

        // Sample preview: matched tokens coloured by role, unknown text stays plain.
        let mut preview_row = div().flex().flex_wrap().items_center().gap_1();
        if self.state.sample.trim().is_empty() {
            preview_row = preview_row.child(
                div()
                    .text_color(c(color::TEXT_TERTIARY))
                    .child("Type a sample line to see which rules match."),
            );
        } else if preview.is_empty() {
            preview_row = preview_row.child(
                div()
                    .text_color(c(color::TEXT_TERTIARY))
                    .child("No rule matches this line."),
            );
        } else {
            for sp in &preview {
                let col = colours.get(sp.role).map(|v| gpui::Hsla::from(gpui::rgb(v)));
                let mut chip = div()
                    .px_1()
                    .rounded(px(size::R_SM))
                    .bg(c(color::RAISED))
                    .font_family(theme::MONO_FONT)
                    .child(sp.text.clone());
                chip = match col {
                    Some(col) => chip.text_color(col),
                    None => chip.text_color(c(color::TEXT_SECONDARY)),
                };
                preview_row = preview_row.child(chip);
            }
        }

        let editing = self.state.editing.is_some();
        let page = div()
            .id("highlight-page")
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
                                            .child("Highlight rules"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(size::UI_SECONDARY))
                                            .text_color(c(color::TEXT_TERTIARY))
                                            .child("Edit the app default rules file or a folder's rules file. Highlighting is a decoration only; invalid lines are shown and skipped."),
                                    ),
                            )
                            .child(
                                Workspace::button("hl-save", "check", "Save rules", true)
                                    .on_click(cx.listener(|this, _, _, cx| this.save(cx))),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(size::UI_SECONDARY))
                                    .text_color(c(color::TEXT_SECONDARY))
                                    .child(format!("Target: {}", self.state.target.label())),
                            )
                            .child(target_chips),
                    )
                    .when_some(self.state.notice.clone(), |d, n| {
                        d.child(
                            div()
                                .px_3()
                                .py_2()
                                .rounded(px(6.0))
                                .bg(c(color::SURFACE))
                                .text_color(c(color::TEXT_SECONDARY))
                                .child(n),
                        )
                    })
                    .child(
                        div()
                            .p_4()
                            .rounded(px(8.0))
                            .bg(c(color::RAISED))
                            .border_1()
                            .border_color(c(color::BORDER))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(if editing { "Edit rule" } else { "Add rule" }),
                            )
                            .child(role_chips)
                            .child(self.pattern_input.clone())
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .when(editing, |d| {
                                        d.child(
                                            Workspace::button("hl-cancel", "close", "Cancel", false)
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.state.cancel_edit();
                                                    this.pattern_input.update(cx, |input, cx| {
                                                        input.set_text("", cx)
                                                    });
                                                    cx.notify();
                                                })),
                                        )
                                    })
                                    .child(
                                        Workspace::button(
                                            "hl-add",
                                            if editing { "check" } else { "plus" },
                                            if editing { "Update rule" } else { "Add rule" },
                                            false,
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| this.submit(cx))),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(size::UI_SECONDARY))
                                    .text_color(c(color::TEXT_SECONDARY))
                                    .child(format!(
                                        "Rules ({}) · {} invalid line(s)",
                                        self.state.rules().len(),
                                        self.state.errors().len()
                                    )),
                            )
                            .child(list),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(size::UI_SECONDARY))
                                    .text_color(c(color::TEXT_SECONDARY))
                                    .child("Preview"),
                            )
                            .child(self.sample_input.clone())
                            .child(preview_row),
                    ),
            );
        self.scroll.wrap(page)
    }
}

fn colour_for_role(role: Role, colours: &myterm_highlight::RoleColours) -> u32 {
    match colours.get(role) {
        Some(v) => v,
        None => match role {
            Role::Error => color::ERROR,
            Role::Warning => color::WARN,
            Role::Success => color::OK,
            _ => color::TEXT_SECONDARY,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "myterm-highlight-editor-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn live_line_checks_flag_bad_lines_and_keep_comments() {
        let text = "# mine\n\nerror  \\bOOPS\\b\npurple  x\nwarning  (unclosed\nwarning\nsuccess  a*\nmuted  \\bslow\\b\n";
        let checks = check_lines(text);
        assert_eq!(checks.len(), 8);
        assert_eq!(checks[0], LineCheck::Text);
        assert_eq!(checks[1], LineCheck::Text);
        assert!(
            matches!(&checks[2], LineCheck::Rule { role: Role::Error, pattern } if pattern == "\\bOOPS\\b")
        );
        assert!(matches!(&checks[3], LineCheck::Error(e) if e.contains("unknown role `purple`")));
        assert!(matches!(&checks[4], LineCheck::Error(_)));
        assert!(matches!(&checks[5], LineCheck::Error(e) if e.contains("expected")));
        assert!(matches!(&checks[6], LineCheck::Error(e) if e.contains("empty")));
        assert!(matches!(
            checks[7],
            LineCheck::Rule {
                role: Role::Muted,
                ..
            }
        ));
        let state = EditorState::new(Target::App, text.into());
        assert_eq!(state.rules().len(), 2);
        assert_eq!(
            state.errors().iter().map(|(n, _)| *n).collect::<Vec<_>>(),
            vec![4, 5, 6, 7]
        );
        assert_eq!(rule_line_indices(text), vec![2, 7]);
    }

    #[test]
    fn add_update_remove_validate_and_keep_comments() {
        let mut state = EditorState::new(
            Target::App,
            "# keep me\nerror  \\bOOPS\\b\nnote not a role\nwarning  \\bslow\\b\n".into(),
        );
        state.role = Role::Success;
        state.pattern = "\\bOK\\b".into();
        state.submit().expect("add");
        assert_eq!(state.rules().len(), 3);
        assert_eq!(
            state.text,
            "# keep me\nerror  \\bOOPS\\b\nnote not a role\nwarning  \\bslow\\b\nsuccess \\bOK\\b\n"
        );
        assert!(state.dirty);
        // Invalid rules are refused and change nothing.
        state.pattern = "".into();
        assert!(state.submit().is_err());
        state.pattern = "(".into();
        assert!(state.submit().is_err());
        state.pattern = "a*".into();
        state.role = Role::Success;
        assert!(state.submit().is_err(), "empty-match pattern refused");
        // Update the first rule (index 0 among valid rules), keeping comments and the invalid line.
        assert!(state.start_edit(0));
        state.role = Role::Warning;
        state.pattern = "\\bUP\\b".into();
        state.submit().expect("update");
        assert_eq!(state.rules()[0], (Role::Warning, "\\bUP\\b".to_string()));
        assert!(
            state
                .text
                .starts_with("# keep me\nwarning \\bUP\\b\nnote not a role\n")
        );
        assert!(state.editing.is_none());
        // Remove the last rule.
        let before = state.rules().len();
        state.remove_rule(before - 1);
        assert_eq!(state.rules().len(), before - 1);
        assert!(state.text.contains("note not a role"));
        // Removing clears a stale edit index.
        assert!(state.start_edit(1));
        state.remove_rule(1);
        assert!(state.editing.is_none());
        assert!(!state.start_edit(99));
    }

    #[test]
    fn preview_matches_sample_with_valid_rules_only() {
        let mut state = EditorState::new(
            Target::App,
            "error  \\bOOPS\\b\nwarning (bad\nsuccess  \\bOK\\b\n".into(),
        );
        state.set_sample("OOPS then OK".into());
        let preview = state.preview();
        assert_eq!(
            preview,
            vec![
                PreviewSpan {
                    text: "OOPS".into(),
                    role: Role::Error
                },
                PreviewSpan {
                    text: "OK".into(),
                    role: Role::Success
                }
            ]
        );
        state.set_sample("nothing here".into());
        assert!(state.preview().is_empty());
    }

    #[test]
    fn save_and_load_round_trip_keeps_valid_and_bad_lines() {
        let dir = temp_dir("roundtrip");
        let text = "# header\nerror  \\bOOPS\\b\nbroken line\nsuccess  \\bOK\\b\n";
        let mut state = EditorState::new(
            Target::Folder(vec!["Servers".into(), "EU".into()]),
            text.into(),
        );
        assert!(!state.dirty);
        let path = state.save_to(&dir).expect("save");
        assert_eq!(
            path,
            dir.join(folder_file_name(&["Servers".into(), "EU".into()]))
        );
        assert!(!state.dirty);
        assert!(state.notice.as_deref().unwrap().contains("1 invalid line"));
        let loaded = EditorState::load(&dir, state.target.clone(), Some(&state.target.file_name()));
        assert_eq!(loaded.text, text);
        assert_eq!(loaded.rules().len(), 2);
        assert_eq!(loaded.errors().len(), 1);
        // Round-trip preserves invalid lines and comments instead of dropping them.
        let mut loaded = loaded;
        loaded.text = format!("{}warning \\bslow\\b\n", loaded.text);
        loaded.dirty = true;
        loaded.save_to(&dir).expect("save again");
        let again = EditorState::load(&dir, state.target.clone(), None);
        assert!(again.text.contains("broken line"));
        assert!(again.text.contains("# header"));
        assert_eq!(again.rules().len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn app_target_uses_highlight_rules_and_folder_names_are_stable() {
        assert_eq!(Target::App.file_name(), "highlight.rules");
        let a = folder_file_name(&["Servers".into(), "EU West".into()]);
        let b = folder_file_name(&["Servers".into(), "EU West".into()]);
        assert_eq!(a, b);
        assert!(a.starts_with("highlight-folder-servers-eu-west-"));
        assert!(a.ends_with(".rules"));
        let c = folder_file_name(&["Servers".into(), "EU-West".into()]);
        assert_ne!(a, c, "different folder paths never share a rules file");
        let dir = temp_dir("app");
        let state = EditorState::load(&dir, Target::App, None);
        assert!(state.text.is_empty());
        assert_eq!(
            rules_path(&dir, &Target::App, None),
            dir.join("highlight.rules")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
