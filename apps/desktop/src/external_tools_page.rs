//! SESS-115: Settings > External tools card (list, add, remove) and the run path (first-run confirmation, then
//! direct spawn). The model and expansion live in `crate::external_tools`.

use super::*;
use crate::external_tools::{self, ExternalTool, ToolContext};

/// The add form's inputs and last notice.
#[derive(Default)]
pub(crate) struct ToolsState {
    pub name: Option<Entity<TextInput>>,
    pub program: Option<Entity<TextInput>>,
    pub args: Option<Entity<TextInput>>,
    /// Last outcome: (text, is an error).
    pub notice: Option<(String, bool)>,
}

fn card_button(id: impl Into<gpui::ElementId>, label: &'static str) -> gpui::Stateful<gpui::Div> {
    crate::workspace::focusable(div().id(id))
        .h(px(28.0))
        .px_3()
        .flex()
        .flex_none()
        .items_center()
        .rounded(px(size::R_MD))
        .border_1()
        .border_color(c(color::SEPARATOR_STRONG))
        .cursor_pointer()
        .hover(|s| s.bg(c(color::HOVER)))
        .text_size(px(size::UI_TEXT))
        .text_color(c(color::TEXT))
        .child(label)
}

impl Workspace {
    /// Creates the add form inputs the first time Settings opens.
    pub(super) fn external_tools_init(&mut self, cx: &mut Context<Self>) {
        if self.tools_ui.name.is_some() {
            return;
        }
        let name = cx.new(|cx| {
            TextInput::new("Tool name, e.g. Ping", "", cx)
                .first_line_paste()
                .max_len(60)
        });
        let program = cx.new(|cx| {
            TextInput::new("Program, e.g. ping", "", cx)
                .mono()
                .first_line_paste()
                .max_len(1024)
        });
        let args = cx.new(|cx| {
            TextInput::new("Arguments, e.g. -c 1 ${host}", "", cx)
                .mono()
                .first_line_paste()
                .max_len(1024)
        });
        for input in [&name, &program, &args] {
            self._subs.push(
                cx.subscribe(input, |_, _, _: &crate::text_input::InputEvent, cx| {
                    cx.notify()
                }),
            );
        }
        self.tools_ui.name = Some(name);
        self.tools_ui.program = Some(program);
        self.tools_ui.args = Some(args);
    }

    fn external_tools_add(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.tools_ui.name.as_ref() else {
            return;
        };
        let name = form.read(cx).text();
        let program = self
            .tools_ui
            .program
            .as_ref()
            .map(|i| i.read(cx).text())
            .unwrap_or_default();
        let args = self
            .tools_ui
            .args
            .as_ref()
            .map(|i| i.read(cx).text())
            .unwrap_or_default();
        match self.tools.add(&name, &program, &args) {
            Ok(t) => match external_tools::save(&self.tools) {
                Ok(()) => {
                    let form = (
                        self.tools_ui.name.clone(),
                        self.tools_ui.program.clone(),
                        self.tools_ui.args.clone(),
                    );
                    for input in [form.0, form.1, form.2].into_iter().flatten() {
                        input.update(cx, |i, cx| i.set_text("", cx));
                    }
                    self.tools_ui.notice = Some((
                        format!("Added \"{}\". Its first run asks for confirmation.", t.name),
                        false,
                    ));
                }
                Err(e) => {
                    self.tools.remove(&t.name);
                    self.tools = external_tools::load();
                    self.tools_ui.notice = Some((format!("Couldn't save the tool: {e}"), true));
                }
            },
            Err(e) => self.tools_ui.notice = Some((e, true)),
        }
        cx.notify();
    }

    fn external_tools_remove(&mut self, name: &str, cx: &mut Context<Self>) {
        if !self.tools.remove(name) {
            return;
        }
        match external_tools::save(&self.tools) {
            Ok(()) => {
                self.tools_ui.notice = Some((format!("Removed \"{name}\"."), false));
            }
            Err(e) => {
                self.tools = external_tools::load();
                self.tools_ui.notice = Some((format!("Couldn't save the tool list: {e}"), true));
            }
        }
        cx.notify();
    }

    /// The Settings card: the tools list and the add form.
    pub(super) fn external_tools_card(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let mut card = div()
            .rounded(px(size::R_LG))
            .bg(c(color::SURFACE))
            .border_1()
            .border_color(c(color::BORDER))
            .shadow(theme::elevation(1))
            .p_4()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_size(px(size::CAPTION))
                    .text_color(c(color::TEXT_SECONDARY))
                    .child(
                        "Run a local program for a saved session from its tree context menu. Arguments are passed \
                         directly (no shell) and expand ${host}, ${port}, ${user} and ${session}; passwords and \
                         secrets are never passed. Each tool asks for confirmation on its first run. Saved on this \
                         computer in external-tools.toml.",
                    ),
            );
        if self.tools.tools.is_empty() {
            card = card.child(
                div()
                    .text_color(c(color::TEXT_TERTIARY))
                    .child("No external tools yet."),
            );
        }
        for (i, t) in self.tools.tools.iter().enumerate() {
            let name = t.name.clone();
            let argv = if t.args.is_empty() {
                String::new()
            } else {
                format!(" {}", t.args.join(" "))
            };
            let state = if t.confirmed {
                "confirmed · runs directly"
            } else {
                "first run asks for confirmation"
            };
            card = card.child(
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
                            .gap_1()
                            .child(
                                div()
                                    .text_color(c(color::TEXT))
                                    .child(format!("{} · {}{}", t.name, t.program, argv)),
                            )
                            .child(
                                div()
                                    .text_size(px(size::CAPTION))
                                    .text_color(c(color::TEXT_TERTIARY))
                                    .child(state),
                            ),
                    )
                    .child(card_button(("tool-remove", i), "Remove").on_click(
                        cx.listener(move |ws, _, _, cx| ws.external_tools_remove(&name, cx)),
                    )),
            );
        }
        let inputs = match (
            self.tools_ui.name.clone(),
            self.tools_ui.program.clone(),
            self.tools_ui.args.clone(),
        ) {
            (Some(name), Some(program), Some(args)) => div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(div().w(px(170.0)).child(name))
                .child(div().w(px(220.0)).child(program))
                .child(div().w(px(260.0)).child(args))
                .child(
                    card_button("tool-add", "Add tool")
                        .on_click(cx.listener(|ws, _, _, cx| ws.external_tools_add(cx))),
                ),
            _ => div(),
        };
        card = card.child(inputs);
        if let Some((msg, err)) = &self.tools_ui.notice {
            card = card.child(
                div()
                    .text_size(px(size::CAPTION))
                    .text_color(c(if *err {
                        color::ERROR
                    } else {
                        color::TEXT_SECONDARY
                    }))
                    .child(msg.clone()),
            );
        }
        card.into_any_element()
    }

    /// The user picked a tool for saved session `id`: ask on its first run, else run it now.
    pub(super) fn external_tool_clicked(
        &mut self,
        id: &str,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = self.entry_by_id(id).cloned() else {
            return;
        };
        let Some(tool) = self.tools.get(name).cloned() else {
            return;
        };
        let ctx = ToolContext::for_entry(&entry);
        let lines = match external_tools::confirm_lines(&tool, &ctx) {
            Ok(l) => l,
            Err(e) => {
                self.banner = Some(format!("Can't run \"{}\": {e}", tool.name));
                cx.notify();
                return;
            }
        };
        if external_tools::needs_confirm(&tool) {
            let prod = self.session_is_prod(Some(id));
            self.ask(
                sidebar_tree::Confirm {
                    title: format!("Run external tool \"{}\"?", tool.name),
                    lines,
                    prod: usize::from(prod),
                    button: "Run tool".into(),
                    action: sidebar_tree::ConfirmAction::ExternalTool {
                        session: id.to_string(),
                        tool,
                    },
                    on_confirm: false,
                },
                window,
                cx,
            );
            return;
        }
        self.run_external_tool(id, &tool, cx);
    }

    /// Spawn the tool directly for saved session `id` and mark it confirmed (after its first accepted run).
    pub(super) fn run_external_tool(
        &mut self,
        id: &str,
        tool: &ExternalTool,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = self.entry_by_id(id).cloned() else {
            return;
        };
        let ctx = ToolContext::for_entry(&entry);
        match external_tools::run(tool, &ctx) {
            Ok(()) => {
                let msg = format!(
                    "Started \"{}\" for {} ({})",
                    tool.name, ctx.session, ctx.host
                );
                if !tool.confirmed {
                    if let Some(t) = self.tools.get_mut(&tool.name) {
                        t.confirmed = true;
                    }
                    if let Err(e) = external_tools::save(&self.tools) {
                        self.banner = Some(format!(
                            "Started \"{}\", but couldn't save the tool state: {e}",
                            tool.name
                        ));
                        cx.notify();
                        return;
                    }
                }
                self.banner = Some(msg);
            }
            Err(e) => self.banner = Some(e),
        }
        cx.notify();
    }
}
