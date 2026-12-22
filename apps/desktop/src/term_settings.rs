//! Settings → Terminal: font, font size and colour scheme (TERM-126), applied live to every terminal pane through the
//! [`crate::theme::TerminalLook`] global. Design review: docs/reviews/ui/FABLE_2026-12-12_terminal-settings.md (local).

use super::*;
use crate::app_settings::TerminalScheme;
use crate::list_picker::{ListPicker, PickItem, PickerEvent, Swatch};
use gpui::{SharedString, Task};
use myterm_terminal::Scheme;

/// The stored Terminal settings (settings.toml `terminal_font`, `terminal_font_size`, `terminal_scheme`).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TermLook {
    /// `None` = the bundled JetBrains Mono.
    pub font: Option<String>,
    pub size: u8,
    pub scheme: TerminalScheme,
    /// Custom colours over the scheme (issue #238); `None`: the scheme's own. A stored list that doesn't read as
    /// 16 to 19 colours counts as none (the row shows the stored text so it can be fixed).
    pub colors: Option<myterm_terminal::ColorOverrides>,
}

impl TermLook {
    pub fn from_settings(s: &crate::app_settings::Settings) -> TermLook {
        TermLook {
            font: s.terminal_font.clone().filter(|f| !f.trim().is_empty()),
            size: s.terminal_font_size,
            scheme: s.terminal_scheme,
            colors: myterm_terminal::ColorOverrides::parse(&s.terminal_colors.join(" "))
                .ok()
                .flatten(),
        }
    }

    /// The base size actually used (a hand-edited value out of range is clamped, not rejected).
    pub fn size_px(&self) -> f32 {
        crate::theme::TerminalLook::clamp_size(f32::from(self.size))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PickerFor {
    Font,
    Scheme,
    Shell,
}

/// The fixed-width font scan: started by the first open of the font picker, once per process.
pub(crate) enum FontScan {
    NotStarted,
    Running(#[allow(dead_code)] Task<()>),
    Done(Vec<String>),
}

/// The local shell scan for the default-shell picker: started by the first open of that picker, once per process
/// (on demand, never at startup: TERM-111 acceptance 4).
pub(crate) enum ShellScan {
    NotStarted,
    Running(#[allow(dead_code)] Task<()>),
    Done(Vec<crate::shells::Profile>),
}

pub(crate) struct TermUi {
    pub size_input: Option<Entity<TextInput>>,
    /// Custom colours (issue #238): the field, and why the last text was refused.
    pub colors_input: Option<Entity<TextInput>>,
    pub colors_error: Option<String>,
    pub picker: Option<(PickerFor, Entity<ListPicker>)>,
    pub scan: FontScan,
    pub shell_scan: ShellScan,
    /// The stored family as measured when applied: `None` = bundled; `Some(None)` = not installed here;
    /// `Some(Some(fixed))` = installed, fixed-width or not.
    pub font_state: Option<Option<bool>>,
    pub font_button: FocusHandle,
    pub scheme_button: FocusHandle,
    pub shell_button: FocusHandle,
    pub generation: u32,
    /// The picker closed by a press outside it, and when: the press on its own button then doesn't reopen it.
    pub closed: Option<(PickerFor, std::time::Instant)>,
    pub subs: Vec<Subscription>,
}

impl TermUi {
    pub fn new(cx: &mut App) -> TermUi {
        TermUi {
            size_input: None,
            colors_input: None,
            colors_error: None,
            picker: None,
            scan: FontScan::NotStarted,
            shell_scan: ShellScan::NotStarted,
            font_state: None,
            font_button: cx.focus_handle(),
            scheme_button: cx.focus_handle(),
            shell_button: cx.focus_handle(),
            generation: 0,
            closed: None,
            subs: Vec::new(),
        }
    }
}

/// The Font size row's help, with the zoom chords taken from the command table the menus and the palette use
/// (review M6), so the text can't drift from the bindings again.
pub(crate) fn size_help() -> String {
    let cmds = crate::palette::commands();
    let key = |id: &str| {
        cmds.iter()
            .find(|c| c.id == id)
            .map(|c| c.shortcut)
            .unwrap_or("")
    };
    format!(
        "Where every terminal pane starts, 8\u{2013}32. {} and {} zoom only the pane you are in, and so does {} + mouse wheel over a pane; {} brings it back to this size.",
        key("a-zoom-in"),
        key("a-zoom-out"),
        if crate::platform::IS_MAC {
            "Control"
        } else {
            "Ctrl"
        },
        key("a-zoom-0")
    )
}

/// The scheme row's text for a choice under theme `t`: "Automatic · MyTerm Night" or the scheme's name.
pub(crate) fn scheme_label(choice: TerminalScheme, t: theme::Theme) -> String {
    match choice.fixed() {
        Some(s) => s.name().to_string(),
        None => format!("Automatic \u{b7} {}", theme::theme_scheme(t).name()),
    }
}

/// A scheme's sample for the picker and the row.
pub(crate) fn swatch(s: Scheme) -> Swatch {
    let p = s.palette();
    Swatch {
        bg: p.background,
        fg: p.foreground,
        colours: [
            p.ansi[1], p.ansi[2], p.ansi[3], p.ansi[4], p.ansi[5], p.ansi[6], p.ansi[7], p.ansi[8],
        ],
    }
}

/// The note under the scheme row: a non-HC scheme chosen while the High contrast theme is on.
pub(crate) fn scheme_note(choice: TerminalScheme, t: theme::Theme) -> Option<&'static str> {
    let s = choice.fixed()?;
    (t == theme::Theme::HighContrast && !s.is_high_contrast())
        .then_some("High contrast is on. This scheme isn\u{2019}t a high-contrast one.")
}

/// The scheme picker's rows: Automatic, then every bundled scheme.
pub(crate) fn scheme_items(t: theme::Theme) -> Vec<PickItem> {
    let auto = theme::theme_scheme(t);
    let mut v = vec![PickItem {
        id: "auto".into(),
        label: "Automatic".into(),
        detail: Some(format!("Now {}", auto.name().trim_start_matches("MyTerm ")).into()),
        swatch: Some(swatch(auto)),
        font: None,
    }];
    for s in Scheme::ALL {
        v.push(PickItem {
            id: s.id().into(),
            label: s.name().into(),
            detail: Some(
                if s.is_high_contrast() {
                    "High contrast"
                } else if s.is_light() {
                    "Light"
                } else {
                    "Dark"
                }
                .into(),
            ),
            swatch: Some(swatch(s)),
            font: None,
        });
    }
    v
}

/// The id a picked scheme row reports, as a choice.
pub(crate) fn scheme_of_id(id: &str) -> TerminalScheme {
    TerminalScheme::ALL
        .into_iter()
        .find(|t| t.fixed().map(Scheme::id) == Some(id))
        .unwrap_or(TerminalScheme::Auto)
}

/// The default-shell picker's rows (TERM-111): the system default, every detected shell, WSL distributions on
/// Windows, and a chosen shell that detection didn't find (marked as not found, once detection is done).
pub(crate) fn shell_items(
    found: Option<&[crate::shells::Profile]>,
    shell: Option<&str>,
    wsl: Option<&str>,
) -> Vec<PickItem> {
    let mut v = vec![PickItem {
        id: "".into(),
        label: format!("System default ({})", crate::platform::local_shell().2).into(),
        detail: None,
        swatch: None,
        font: None,
    }];
    let Some(found) = found else {
        return v;
    };
    let mut listed = shell.is_none() && wsl.is_none();
    for p in found {
        let (id, detail) = match &p.wsl_distro {
            Some(d) => (format!("wsl:{d}"), format!("wsl.exe -d {d}")),
            None => (p.path.clone(), p.path.clone()),
        };
        listed |= match (&p.wsl_distro, shell, wsl) {
            (Some(d), _, Some(w)) => d == w,
            (None, Some(s), None) => p.path == s,
            _ => false,
        };
        v.push(PickItem {
            id: id.into(),
            label: p.name.clone().into(),
            detail: Some(detail.into()),
            swatch: None,
            font: None,
        });
    }
    if !listed {
        match (wsl, shell) {
            (Some(d), _) => v.push(PickItem {
                id: format!("wsl:{d}").into(),
                label: format!("WSL \u{b7} {d} (not found)").into(),
                detail: Some("Not on this computer: new tabs open the system default.".into()),
                swatch: None,
                font: None,
            }),
            (None, Some(s)) => v.push(PickItem {
                id: s.to_string().into(),
                label: format!("{} (not found)", crate::shells::display_name(s)).into(),
                detail: Some(s.to_string().into()),
                swatch: None,
                font: None,
            }),
            (None, None) => {}
        }
    }
    v
}

/// What a picked default-shell row id means: `(shell path, WSL distribution)`. Empty = the system default.
pub(crate) fn shell_of_id(id: &str) -> (Option<String>, Option<String>) {
    if id.is_empty() {
        (None, None)
    } else if let Some(d) = id.strip_prefix("wsl:") {
        (None, Some(d.to_string()))
    } else {
        (Some(id.to_string()), None)
    }
}

/// Loads a terminal colour scheme from a TOML file (APP-002 acceptance 4: import in a documented format).
/// Returns the scheme, or an error if the file is missing, unreadable, or contains an unknown scheme.
/// Never crashes on hostile or malformed input.
#[allow(dead_code)]
pub(crate) fn load_terminal_scheme_from_file(
    path: &std::path::Path,
) -> Result<TerminalScheme, String> {
    let content =
        std::fs::read_to_string(path).map_err(|e| format!("cannot read {:?}: {e}", path))?;
    #[derive(serde::Deserialize)]
    struct SchemeFile {
        terminal_scheme: String,
    }
    let value: SchemeFile =
        toml::from_str(&content).map_err(|e| format!("invalid TOML in {:?}: {e}", path))?;
    let scheme = match value.terminal_scheme.as_str() {
        "auto" => TerminalScheme::Auto,
        "night" => TerminalScheme::Night,
        "day" => TerminalScheme::Day,
        "night-hc" => TerminalScheme::NightHc,
        "slate" => TerminalScheme::Slate,
        "sand" => TerminalScheme::Sand,
        _ => {
            return Err(format!(
                "unknown terminal scheme '{}' in {:?}",
                value.terminal_scheme, path
            ));
        }
    };
    Ok(scheme)
}

/// The font picker's rows from a finished scan (or none yet: just the bundled face).
pub(crate) fn font_items(found: &[String]) -> Vec<PickItem> {
    crate::term_fonts::rows(found, cfg!(windows))
        .into_iter()
        .map(|r| PickItem {
            id: r.family.clone().unwrap_or_default().into(),
            label: r.label.into(),
            detail: r.detail.map(Into::into),
            swatch: None,
            font: Some(theme::terminal_font(r.family.as_deref())),
        })
        .collect()
}

impl Workspace {
    /// Builds the [`crate::theme::TerminalLook`] from the stored settings and installs it: every pane takes it on its
    /// next frame (visible ones now; background tabs when shown). A stored family that isn't installed draws the
    /// bundled face (the row says so) and stays stored.
    pub(super) fn apply_terminal_look(&mut self, cx: &mut Context<Self>) {
        let family = self.term_look.font.clone();
        let state = family.as_deref().map(|f| {
            let ts = cx.text_system().clone();
            crate::term_fonts::measure(&ts, f)
        });
        self.term_ui.font_state = state;
        let font = match (&family, state) {
            (Some(f), Some(Some(_))) => theme::terminal_font(Some(f)),
            _ => theme::mono_font(),
        };
        self.term_ui.generation = self.term_ui.generation.wrapping_add(1);
        cx.set_global(theme::TerminalLook {
            font,
            generation: self.term_ui.generation,
            size: self.term_look.size_px(),
            scheme: self.term_look.scheme.fixed(),
            colors: self.term_look.colors,
        });
        cx.refresh_windows();
    }

    /// Sets the custom colours (issue #238), every pane takes them on its next frame. `None`: the scheme's own.
    pub(super) fn set_term_colors(
        &mut self,
        colors: Option<myterm_terminal::ColorOverrides>,
        cx: &mut Context<Self>,
    ) {
        self.term_ui.colors_error = None;
        let text = colors.map(|c| c.to_words().join(" ")).unwrap_or_default();
        if let Some(input) = self.term_ui.colors_input.clone()
            && input.read(cx).text() != text
        {
            input.update(cx, |i, cx| i.set_text(&text, cx));
        }
        if self.term_look.colors != colors {
            self.term_look.colors = colors;
            let mut look = theme::terminal_look(cx).clone();
            look.colors = colors;
            cx.set_global(look);
            cx.refresh_windows();
            self.save_settings();
        }
        cx.notify();
    }

    /// Commits what the colours field holds (Enter, leaving the field): 16 to 19 colours apply, an empty field goes
    /// back to the scheme's colours, anything else keeps the colours in use and says what is wrong.
    pub(super) fn commit_term_colors(&mut self, cx: &mut Context<Self>) {
        let Some(input) = self.term_ui.colors_input.clone() else {
            return;
        };
        let text = input.read(cx).text();
        match myterm_terminal::ColorOverrides::parse(&text) {
            Ok(colors) => self.set_term_colors(colors, cx),
            Err(e) => {
                self.term_ui.colors_error = Some(e);
                cx.notify();
            }
        }
    }

    pub(super) fn set_term_font(&mut self, family: Option<String>, cx: &mut Context<Self>) {
        self.term_look.font = family.filter(|f| !f.trim().is_empty());
        self.apply_terminal_look(cx);
        self.save_settings();
        cx.notify();
    }

    pub(super) fn set_term_size(&mut self, size: u8, cx: &mut Context<Self>) {
        let size = (size as f32).clamp(size::TERMINAL_FONT_MIN, size::TERMINAL_FONT_MAX) as u8;
        if let Some(input) = self.term_ui.size_input.clone() {
            input.update(cx, |i, cx| i.set_text(&size.to_string(), cx));
        }
        if size == self.term_look.size {
            return;
        }
        self.term_look.size = size;
        self.apply_terminal_look(cx);
        self.save_settings();
        cx.notify();
    }

    pub(super) fn set_term_scheme(&mut self, scheme: TerminalScheme, cx: &mut Context<Self>) {
        self.term_look.scheme = scheme;
        // The scheme needs no new font metrics: only the palette changes (panes compare it every frame).
        let mut look = theme::terminal_look(cx).clone();
        look.scheme = scheme.fixed();
        cx.set_global(look);
        cx.refresh_windows();
        self.save_settings();
        cx.notify();
    }

    /// Settings > Terminal > Default shell (TERM-111): the shell new local tabs open, saved to settings.toml. The
    /// choice is checked when a tab opens; a vanished shell falls back to the system one with a notice.
    pub(super) fn set_default_shell(
        &mut self,
        shell: Option<String>,
        wsl: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let wsl = wsl.map(|d| d.trim().to_string()).filter(|d| !d.is_empty());
        let shell = shell
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let shell = if wsl.is_some() { None } else { shell };
        if self.default_shell == shell && self.default_shell_wsl == wsl {
            return;
        }
        self.default_shell = shell;
        self.default_shell_wsl = wsl;
        self.save_settings();
        cx.notify();
    }

    /// Commits what the size field holds (Enter, leaving the field): a number is clamped to 8–32, anything else
    /// puts the current size back.
    pub(super) fn commit_term_size(&mut self, cx: &mut Context<Self>) {
        let Some(input) = self.term_ui.size_input.clone() else {
            return;
        };
        let text = input.read(cx).text();
        match text.trim().parse::<u16>() {
            Ok(n) => self.set_term_size(n.min(255) as u8, cx),
            Err(_) => {
                let now = self.term_look.size.to_string();
                input.update(cx, |i, cx| i.set_text(&now, cx));
            }
        }
    }

    /// The size field, made with the Settings page.
    pub(super) fn term_settings_init(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.term_ui.size_input.is_some() {
            return;
        }
        let input = cx.new(|cx| {
            TextInput::new("13", &self.term_look.size.to_string(), cx)
                .mono()
                .first_line_paste()
                .max_len(3)
        });
        let focus = input.read(cx).focus_handle(cx);
        // Committed when the field loses focus, never per keystroke (typing 14 must not pass through 1).
        self.term_ui
            .subs
            .push(cx.on_blur(&focus, window, |ws, _, cx| ws.commit_term_size(cx)));
        self.term_ui.size_input = Some(input);
        let now = self
            .term_look
            .colors
            .map(|c| c.to_words().join(" "))
            .unwrap_or_default();
        let colors = cx.new(|cx| {
            TextInput::new(
                "#000000 #BB0000 #00BB00 … (16 colours, then foreground, background, cursor)",
                &now,
                cx,
            )
            .mono()
            .max_len(8192)
        });
        let focus = colors.read(cx).focus_handle(cx);
        self.term_ui
            .subs
            .push(cx.on_blur(&focus, window, |ws, _, cx| ws.commit_term_colors(cx)));
        self.term_ui.colors_input = Some(colors);
    }

    pub(super) fn open_term_picker(
        &mut self,
        which: PickerFor,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .term_ui
            .picker
            .as_ref()
            .is_some_and(|(w, _)| *w == which)
        {
            return;
        }
        let picker = match which {
            PickerFor::Font => {
                let found = match &self.term_ui.scan {
                    FontScan::Done(f) => Some(f.clone()),
                    _ => None,
                };
                let selected: SharedString = self.term_look.font.clone().unwrap_or_default().into();
                let items = font_items(found.as_deref().unwrap_or_default());
                let picker = cx.new(|cx| {
                    let mut p = ListPicker::new("Font", items, selected, true, cx);
                    p.set_footer(Some(
                        "Installed a font just now? Restart MyTerm to see it.".into(),
                    ));
                    p
                });
                match found {
                    Some(f) => self.font_scan_done_note(&picker, &f, cx),
                    None => {
                        picker.update(cx, |p, cx| {
                            p.set_status(Some("Looking for fixed-width fonts\u{2026}".into()), cx)
                        });
                        self.start_font_scan(cx);
                    }
                }
                picker
            }
            PickerFor::Scheme => {
                let selected: SharedString = self
                    .term_look
                    .scheme
                    .fixed()
                    .map_or("auto", Scheme::id)
                    .into();
                let items = scheme_items(theme::theme());
                cx.new(|cx| ListPicker::new("Colour scheme", items, selected, false, cx))
            }
            PickerFor::Shell => {
                let selected: SharedString = match (&self.default_shell_wsl, &self.default_shell) {
                    (Some(d), _) => format!("wsl:{d}").into(),
                    (None, Some(s)) => s.clone().into(),
                    (None, None) => "".into(),
                };
                let found = match &self.term_ui.shell_scan {
                    ShellScan::Done(f) => Some(f.clone()),
                    _ => None,
                };
                let items = shell_items(
                    found.as_deref(),
                    self.default_shell.as_deref(),
                    self.default_shell_wsl.as_deref(),
                );
                let picker = cx.new(|cx| {
                    let mut p = ListPicker::new("Default shell", items, selected, true, cx);
                    p.set_footer(Some(
                        "New local tabs open this shell. Saved sessions keep their own.".into(),
                    ));
                    p
                });
                match found {
                    Some(_) => {}
                    None => {
                        picker.update(cx, |p, cx| {
                            p.set_status(Some("Looking for shells\u{2026}".into()), cx)
                        });
                        self.start_shell_scan(cx);
                    }
                }
                picker
            }
        };
        let sub = cx.subscribe_in(
            &picker,
            window,
            move |ws, _, ev: &PickerEvent, window, cx| {
                if let PickerEvent::Picked(id) = ev {
                    match which {
                        PickerFor::Font => {
                            let family = (!id.is_empty()).then(|| id.to_string());
                            ws.set_term_font(family, cx);
                        }
                        PickerFor::Scheme => ws.set_term_scheme(scheme_of_id(id), cx),
                        PickerFor::Shell => {
                            let (shell, wsl) = shell_of_id(id);
                            ws.set_default_shell(shell, wsl, cx);
                        }
                    }
                }
                ws.close_term_picker(window, cx);
            },
        );
        self.term_ui.subs.push(sub);
        window.focus(&picker.read(cx).focus_handle(cx), cx);
        self.term_ui.picker = Some((which, picker));
        cx.notify();
    }

    /// Closes the picker and gives the keyboard back to the button it opened from.
    pub(super) fn close_term_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((which, _)) = self.term_ui.picker.take() {
            self.term_ui.closed = Some((which, std::time::Instant::now()));
            let button = match which {
                PickerFor::Font => self.term_ui.font_button.clone(),
                PickerFor::Scheme => self.term_ui.scheme_button.clone(),
                PickerFor::Shell => self.term_ui.shell_button.clone(),
            };
            window.focus(&button, cx);
            cx.notify();
        }
    }

    fn start_font_scan(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.term_ui.scan, FontScan::NotStarted) {
            return;
        }
        let ts = cx.text_system().clone();
        let work = cx
            .background_executor()
            .spawn(async move { crate::term_fonts::scan(ts) });
        let task = cx.spawn(async move |ws, cx| {
            let found = work.await;
            let _ = ws.update(cx, |ws, cx| {
                if let Some((PickerFor::Font, picker)) = ws.term_ui.picker.clone() {
                    let items = font_items(&found);
                    picker.update(cx, |p, cx| {
                        p.set_items(items, cx);
                        p.set_status(None, cx);
                    });
                    ws.font_scan_done_note(&picker, &found, cx);
                }
                ws.term_ui.scan = FontScan::Done(found);
                cx.notify();
            });
        });
        self.term_ui.scan = FontScan::Running(task);
    }

    fn start_shell_scan(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.term_ui.shell_scan, ShellScan::NotStarted) {
            return;
        }
        let task = cx.spawn(async move |ws, cx| {
            let found = cx.background_spawn(async { crate::shells::detect() }).await;
            let _ = ws.update(cx, |ws, cx| {
                let picker = ws.term_ui.picker.clone();
                if let Some((PickerFor::Shell, picker)) = picker {
                    let items = shell_items(
                        Some(&found),
                        ws.default_shell.as_deref(),
                        ws.default_shell_wsl.as_deref(),
                    );
                    picker.update(cx, |p, cx| {
                        p.set_items(items, cx);
                        p.set_status(None, cx);
                    });
                }
                ws.term_ui.shell_scan = ShellScan::Done(found);
                cx.notify();
            });
        });
        self.term_ui.shell_scan = ShellScan::Running(task);
    }

    fn font_scan_done_note(&self, picker: &Entity<ListPicker>, found: &[String], cx: &mut App) {
        let only_bundled = font_items(found).len() == 1;
        picker.update(cx, |p, cx| {
            p.set_only_note(
                only_bundled.then(|| {
                    format!(
                        "No other fixed-width fonts found on this computer. {} is built in.",
                        theme::MONO_FONT
                    )
                    .into()
                }),
                cx,
            )
        });
    }

    /// A button that opens a picker: the current value and a chevron, with the picker anchored under it.
    fn picker_button(
        &self,
        which: PickerFor,
        face: Option<gpui::Font>,
        sample: Option<Swatch>,
        label: String,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let (id, focus) = match which {
            PickerFor::Font => ("set-term-font", self.term_ui.font_button.clone()),
            PickerFor::Scheme => ("set-term-scheme", self.term_ui.scheme_button.clone()),
            PickerFor::Shell => ("set-default-shell", self.term_ui.shell_button.clone()),
        };
        let open = self
            .term_ui
            .picker
            .as_ref()
            .filter(|(w, _)| *w == which)
            .map(|(_, p)| p.clone());
        let swatch = sample.map(|s| {
            let mut strip = div()
                .flex()
                .flex_none()
                .gap(px(1.0))
                .p(px(2.0))
                .rounded(px(size::R_SM))
                .bg(theme::lit(s.bg))
                .border_1()
                .border_color(c(color::SEPARATOR_STRONG));
            for col in s.colours.iter().take(6) {
                strip = strip.child(div().size(px(7.0)).rounded(px(2.0)).bg(theme::lit(*col)));
            }
            strip
        });
        let button = focusable(div().id(id))
            .track_focus(&focus)
            .h(px(28.0))
            .w(px(crate::list_picker::WIDTH - 40.0))
            .px(px(10.0))
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(size::R_MD))
            .bg(c(color::RAISED))
            .border_1()
            .border_color(c(color::CONTROL_BORDER))
            .text_color(c(color::TEXT))
            .when(!enabled, |d| d.opacity(0.45))
            .when(enabled, |d| {
                d.cursor_pointer()
                    .on_click(cx.listener(move |ws, _, window, cx| {
                        let just_closed = ws.term_ui.closed.is_some_and(|(w, at)| {
                            w == which && at.elapsed() < std::time::Duration::from_millis(300)
                        });
                        if ws.term_ui.picker.as_ref().is_some_and(|(w, _)| *w == which) {
                            ws.close_term_picker(window, cx);
                        } else if !just_closed {
                            ws.open_term_picker(which, window, cx);
                        }
                    }))
                    .on_key_down(cx.listener(move |ws, ev: &KeyDownEvent, window, cx| {
                        if ev.keystroke.key == "down" {
                            ws.open_term_picker(which, window, cx);
                            cx.stop_propagation();
                        }
                    }))
            })
            .children(swatch)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .when_some(face, |d, f| d.font(f))
                    .child(label),
            )
            .child(icon("chevron-down", 14.0, color::TEXT_SECONDARY));
        div().relative().child(button).when_some(open, |d, picker| {
            d.child(
                div().absolute().top_full().right_0().child(
                    gpui::deferred(
                        gpui::anchored()
                            .anchor(gpui::Anchor::TopRight)
                            .snap_to_window_with_margin(px(8.0))
                            .child(div().pt(px(4.0)).child(picker)),
                    )
                    .with_priority(2),
                ),
            )
        })
    }

    pub(super) fn term_font_control(
        &self,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let look_font = theme::terminal_look(cx).font.clone();
        let label = match &self.term_look.font {
            None => format!("{} (bundled)", theme::MONO_FONT),
            Some(f) => f.clone(),
        };
        let note = crate::term_fonts::note(self.term_look.font.as_deref(), self.term_ui.font_state);
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(self.picker_button(PickerFor::Font, Some(look_font), None, label, enabled, cx))
            .when_some(note, |d, n| {
                d.child(
                    div()
                        .max_w(px(crate::list_picker::WIDTH - 40.0))
                        .text_size(px(size::UI_SECONDARY))
                        .text_color(c(color::TEXT_SECONDARY))
                        .child(n),
                )
            })
            .into_any_element()
    }

    /// Settings > Terminal > Default shell (TERM-111): the picker and, when the stored shell isn't on this
    /// computer, a note that new tabs will open the system shell and say so.
    pub(super) fn default_shell_control(
        &self,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let label = match (&self.default_shell_wsl, &self.default_shell) {
            (Some(d), _) => format!("WSL \u{b7} {d}"),
            (None, Some(s)) => crate::shells::display_name(s),
            (None, None) => format!("System default ({})", crate::platform::local_shell().2),
        };
        let missing = self.default_shell_wsl.is_none()
            && self.default_shell.as_deref().is_some_and(|s| {
                let p = std::path::Path::new(s);
                !p.is_absolute() || !crate::platform::is_executable(p)
            });
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(self.picker_button(PickerFor::Shell, None, None, label, enabled, cx))
            .when(missing, |d| {
                d.child(
                    div()
                        .max_w(px(crate::list_picker::WIDTH - 40.0))
                        .text_size(px(size::UI_SECONDARY))
                        .text_color(c(color::WARN))
                        .child("Not found on this computer. New tabs open the system default and a notice says so."),
                )
            })
            .into_any_element()
    }

    pub(super) fn term_size_control(
        &self,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let size = self.term_look.size;
        let step = |id: &'static str, ic: &'static str, delta: i8, on: bool| {
            focusable(div().id(id))
                .size(px(28.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(size::R_MD))
                .bg(c(color::RAISED))
                .border_1()
                .border_color(c(color::BORDER))
                .when(!on, |d| d.opacity(0.45))
                .when(on, |d| {
                    d.cursor_pointer()
                        .on_click(cx.listener(move |ws, _, _, cx| {
                            let now = i16::from(ws.term_look.size);
                            ws.set_term_size((now + i16::from(delta)).clamp(0, 255) as u8, cx);
                        }))
                })
                .child(icon(ic, 14.0, color::TEXT_SECONDARY))
        };
        let min = size::TERMINAL_FONT_MIN as u8;
        let max = size::TERMINAL_FONT_MAX as u8;
        div()
            .flex()
            .items_center()
            .gap_1()
            .when(!enabled, |d| d.opacity(0.45))
            .child(step(
                "set-term-size-down",
                "minus",
                -1,
                enabled && size > min,
            ))
            .child(
                div()
                    .id("set-term-size")
                    .w(px(48.0))
                    // Enter commits; ↑ ↓ step by one while the field has focus (review S5).
                    .on_key_down(cx.listener(|ws, ev: &KeyDownEvent, _, cx| {
                        match ev.keystroke.key.as_str() {
                            "enter" => ws.commit_term_size(cx),
                            "up" | "down" => {
                                let up = ev.keystroke.key == "up";
                                let now = i16::from(ws.term_look.size);
                                ws.set_term_size(
                                    (now + if up { 1 } else { -1 }).clamp(0, 255) as u8,
                                    cx,
                                );
                            }
                            _ => return,
                        }
                        cx.stop_propagation();
                    }))
                    .when(enabled, |d| d.children(self.term_ui.size_input.clone()))
                    .when(!enabled, |d| d.child(size.to_string())),
            )
            .child(step("set-term-size-up", "plus", 1, enabled && size < max))
            .child(
                div()
                    .pl_1()
                    .text_size(px(size::UI_SECONDARY))
                    .text_color(c(color::TEXT_SECONDARY))
                    .child("px"),
            )
            .into_any_element()
    }

    pub(super) fn term_scheme_control(
        &self,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let t = theme::theme();
        let choice = self.term_look.scheme;
        let now = choice.fixed().unwrap_or_else(|| theme::theme_scheme(t));
        let note = scheme_note(choice, t);
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(self.picker_button(
                PickerFor::Scheme,
                None,
                Some(swatch(now)),
                scheme_label(choice, t),
                enabled,
                cx,
            ))
            .when_some(note, |d, n| {
                d.child(
                    div()
                        .max_w(px(crate::list_picker::WIDTH - 40.0))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_size(px(size::UI_SECONDARY))
                                .text_color(c(color::TEXT_SECONDARY))
                                .child(n),
                        )
                        .when(enabled, |d| {
                            d.child(
                                Self::button_kind(
                                    "set-term-scheme-hc",
                                    "contrast",
                                    "Use MyTerm Night HC",
                                    ButtonKind::Secondary,
                                )
                                .on_click(cx.listener(
                                    |ws, _, _, cx| ws.set_term_scheme(TerminalScheme::NightHc, cx),
                                )),
                            )
                        }),
                )
            })
            .into_any_element()
    }
}

impl Workspace {
    /// Settings → Terminal → Custom colours (issue #238): the field (paste a list of colours or a palette script),
    /// the 16 colours in use as swatches, and a Classic VGA button.
    pub(super) fn term_colors_control(
        &self,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let in_use = self.term_look.colors;
        let swatches = in_use.map(|o| {
            let mut row = div().flex().flex_wrap().gap(px(2.0));
            for (i, col) in o.ansi.iter().enumerate() {
                row = row.child(
                    div()
                        .id(("term-color-swatch", i))
                        .size(px(16.0))
                        .rounded(px(3.0))
                        .border_1()
                        .border_color(c(color::BORDER))
                        .bg(gpui::rgb(*col))
                        .tooltip(crate::files_panel::tip(
                            format!("ANSI {i}: #{col:06X}"),
                            &[],
                        )),
                );
            }
            row
        });
        div()
            .flex()
            .flex_col()
            .gap_1()
            .w(px(crate::list_picker::WIDTH))
            .max_w_full()
            .when(!enabled, |d| d.opacity(0.45))
            .child(
                div()
                    .id("set-term-colors")
                    .on_key_down(cx.listener(|ws, ev: &KeyDownEvent, _, cx| {
                        if ev.keystroke.key == "enter" {
                            ws.commit_term_colors(cx);
                            cx.stop_propagation();
                        }
                    }))
                    .when(enabled, |d| d.children(self.term_ui.colors_input.clone())),
            )
            .when_some(self.term_ui.colors_error.clone(), |d, e| {
                d.child(
                    div()
                        .text_size(px(size::UI_SECONDARY))
                        .text_color(c(color::ERROR))
                        .child(e),
                )
            })
            .children(swatches)
            .when(enabled, |d| {
                d.child(
                    div().flex().child(
                        Self::button_kind(
                            "set-term-colors-classic",
                            "contrast",
                            "Classic VGA colours",
                            ButtonKind::Secondary,
                        )
                        .on_click(cx.listener(|ws, _, _, cx| {
                            ws.set_term_colors(
                                Some(myterm_terminal::ColorOverrides::from_list(
                                    &myterm_terminal::CLASSIC_COLORS,
                                )),
                                cx,
                            )
                        })),
                    ),
                )
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_size_help_names_the_bound_zoom_chords() {
        let help = size_help();
        if crate::platform::IS_MAC {
            assert!(
                help.contains("⌘=") && help.contains("⌘-") && help.contains("⌘0"),
                "{help}"
            );
        } else {
            assert!(
                help.contains("Ctrl+=") && help.contains("Ctrl+-") && help.contains("Ctrl+0"),
                "{help}"
            );
            assert!(!help.contains("Ctrl+Shift"), "{help}");
        }
        let wheel = if crate::platform::IS_MAC {
            "Control + mouse wheel"
        } else {
            "Ctrl + mouse wheel"
        };
        assert!(help.contains(wheel), "issue #278: {help}");
    }

    #[test]
    fn scheme_rows_round_trip_to_choices() {
        let items = scheme_items(theme::Theme::Light);
        assert_eq!(items.len(), 1 + Scheme::ALL.len());
        assert_eq!(items[0].id.as_ref(), "auto");
        assert!(
            items[0].detail.as_deref().unwrap().contains("Day"),
            "Automatic says what it is now"
        );
        assert_eq!(scheme_of_id("auto"), TerminalScheme::Auto);
        for it in &items[1..] {
            let choice = scheme_of_id(&it.id);
            assert_eq!(choice.fixed().map(Scheme::id), Some(it.id.as_ref()));
        }
        assert_eq!(scheme_of_id("neon"), TerminalScheme::Auto);
        assert_eq!(
            scheme_label(TerminalScheme::Auto, theme::Theme::Dark),
            "Automatic \u{b7} MyTerm Night"
        );
        assert_eq!(
            scheme_label(TerminalScheme::Sand, theme::Theme::Dark),
            "MyTerm Sand"
        );
    }

    /// Review S1: the user's scheme is kept in High contrast, with a note only when it isn't a high-contrast one.
    #[test]
    fn high_contrast_notes_a_chosen_scheme_but_never_replaces_it() {
        use theme::Theme as T;
        assert!(scheme_note(TerminalScheme::Slate, T::HighContrast).is_some());
        assert!(scheme_note(TerminalScheme::NightHc, T::HighContrast).is_none());
        assert!(scheme_note(TerminalScheme::Auto, T::HighContrast).is_none());
        assert!(scheme_note(TerminalScheme::Slate, T::Dark).is_none());
        let look = theme::TerminalLook {
            scheme: TerminalScheme::Sand.fixed(),
            ..theme::TerminalLook::default()
        };
        assert_eq!(look.scheme_for(T::HighContrast), Scheme::Sand);
        assert_eq!(
            theme::TerminalLook::default().scheme_for(T::HighContrast),
            Scheme::NightHc
        );
    }

    /// TERM-111 acceptance 3: the default-shell picker lists the system default, the detected shells (WSL
    /// distributions too on Windows), keeps a chosen shell that is gone visible as not found, and ids round-trip.
    #[test]
    fn default_shell_rows_list_every_choice_and_round_trip() {
        let profiles = vec![
            crate::shells::Profile {
                name: "zsh".into(),
                path: "/bin/zsh".into(),
                wsl_distro: None,
            },
            crate::shells::Profile {
                name: "PowerShell 7".into(),
                path: "C:\\Program Files\\PowerShell\\7\\pwsh.exe".into(),
                wsl_distro: None,
            },
            crate::shells::Profile {
                name: "WSL \u{b7} Ubuntu".into(),
                path: "C:\\Windows\\System32\\wsl.exe".into(),
                wsl_distro: Some("Ubuntu".into()),
            },
        ];
        let items = shell_items(Some(&profiles), None, None);
        assert_eq!(items.len(), 4, "system default + three shells");
        assert_eq!(items[0].id.as_ref(), "");
        assert!(
            items[0].label.as_ref().starts_with("System default"),
            "{}",
            items[0].label
        );
        assert_eq!(items[1].id.as_ref(), "/bin/zsh");
        assert_eq!(items[1].detail.as_deref(), Some("/bin/zsh"));
        assert_eq!(items[3].id.as_ref(), "wsl:Ubuntu");
        assert_eq!(items[3].label.as_ref(), "WSL \u{b7} Ubuntu");
        assert_eq!(items[3].detail.as_deref(), Some("wsl.exe -d Ubuntu"));
        // While detection runs only the system default is listed (no false "not found").
        assert_eq!(shell_items(None, Some("/gone/fish"), None).len(), 1);
        // A chosen shell that is gone stays visible and selected.
        let items = shell_items(Some(&profiles), Some("/gone/fish"), None);
        assert_eq!(items.len(), 5);
        assert_eq!(items[4].id.as_ref(), "/gone/fish");
        assert!(
            items[4].label.as_ref().contains("fish")
                && items[4].label.as_ref().contains("not found"),
            "{}",
            items[4].label
        );
        let items = shell_items(Some(&profiles), None, Some("Debian"));
        assert!(
            items
                .last()
                .expect("row")
                .label
                .as_ref()
                .contains("WSL \u{b7} Debian")
        );
        // A detected shell is not repeated as not found.
        assert_eq!(
            shell_items(Some(&profiles), Some("/bin/zsh"), None).len(),
            4
        );
        assert_eq!(shell_items(Some(&profiles), None, Some("Ubuntu")).len(), 4);
        // Ids parse back.
        assert_eq!(shell_of_id(""), (None, None));
        assert_eq!(
            shell_of_id("/bin/zsh"),
            (Some("/bin/zsh".to_string()), None)
        );
        assert_eq!(
            shell_of_id("wsl:Ubuntu-24.04"),
            (None, Some("Ubuntu-24.04".to_string()))
        );
    }

    #[test]
    fn font_rows_draw_each_family_in_its_own_face_with_the_bundled_one_first() {
        let items = font_items(&["Courier New".to_string()]);
        assert_eq!(items[0].id.as_ref(), "", "the bundled face");
        assert_eq!(
            items[0].font.as_ref().map(|f| f.family.as_ref()),
            Some(theme::MONO_FONT)
        );
        assert_eq!(
            items[1].font.as_ref().map(|f| f.family.as_ref()),
            Some("Courier New")
        );
        // A chosen family falls back to the bundled face for glyphs it lacks.
        let f = theme::terminal_font(Some("Courier New"));
        assert!(format!("{:?}", f.fallbacks).contains(theme::MONO_FONT));
    }

    /// APP-002 acceptance 4: importing a scheme file in a documented format applies it;
    /// malformed/hostile input is rejected with an error and never crashes.
    #[test]
    fn load_terminal_scheme_from_file_applies_and_rejects() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("myterm-scheme-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");

        // 1. Valid scheme file applies.
        let valid = dir.join("valid.toml");
        std::fs::File::create(&valid)
            .and_then(|mut f| f.write_all(b"terminal_scheme = \"slate\"\n"))
            .expect("write valid scheme");
        assert_eq!(
            load_terminal_scheme_from_file(&valid),
            Ok(TerminalScheme::Slate),
            "valid scheme file"
        );

        // 2. Missing file is an error, not a crash.
        let missing = dir.join("missing.toml");
        assert!(
            load_terminal_scheme_from_file(&missing).is_err(),
            "missing file must error"
        );

        // 3. Malformed TOML is an error, not a crash.
        let malformed = dir.join("malformed.toml");
        std::fs::File::create(&malformed)
            .and_then(|mut f| f.write_all(b"terminal_scheme = \n"))
            .expect("write malformed");
        assert!(
            load_terminal_scheme_from_file(&malformed).is_err(),
            "malformed TOML must error"
        );

        // 4. Unknown scheme name (fuzz input) is rejected, defaults nowhere.
        let unknown = dir.join("unknown.toml");
        std::fs::File::create(&unknown)
            .and_then(|mut f| f.write_all(b"terminal_scheme = \"neon-laser-rainbow\"\n"))
            .expect("write unknown scheme");
        assert!(
            load_terminal_scheme_from_file(&unknown).is_err(),
            "unknown scheme must error"
        );

        // 5. Missing key is an error.
        let no_key = dir.join("no_key.toml");
        std::fs::File::create(&no_key)
            .and_then(|mut f| f.write_all(b"other_key = 1\n"))
            .expect("write no-key");
        assert!(
            load_terminal_scheme_from_file(&no_key).is_err(),
            "missing key must error"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
