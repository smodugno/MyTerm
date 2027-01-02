//! TERM-108: live per-pane overrides applied without reconnecting.
//!
//! A pane can override its font size, charset, colour scheme, keyword highlighting and read-only state for the
//! running session. The pure model is tested here; `terminal_view.rs` applies it live from the pane menu.

use myterm_sessions::Charset;
use myterm_terminal::Scheme;

/// The live overrides of one pane. `None` / `false` means "follow the app/session setting".
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PaneOverrides {
    /// Font size in points (clamped to the terminal range); the family stays the app setting.
    pub font_size: Option<f32>,
    pub charset: Option<Charset>,
    pub scheme: Option<Scheme>,
    pub highlight: Option<bool>,
    pub read_only: bool,
}

impl PaneOverrides {
    /// True when nothing is overridden (the pane follows the app and session settings).
    pub fn is_default(&self) -> bool {
        self.font_size.is_none()
            && self.charset.is_none()
            && self.scheme.is_none()
            && self.highlight.is_none()
            && !self.read_only
    }

    /// Clears every override, back to the app and session settings.
    pub fn reset(&mut self) {
        *self = PaneOverrides::default();
    }

    /// The font size to draw with: the override (or the base size) plus the pane's zoom, clamped.
    pub fn effective_size(&self, base: f32, zoom: f32) -> f32 {
        crate::theme::TerminalLook::clamp_size(self.font_size.unwrap_or(base) + zoom)
    }

    /// The charset to decode with: the override, else the session/app setting.
    pub fn effective_charset(&self, base: Charset) -> Charset {
        self.charset.unwrap_or(base)
    }

    /// The colour scheme: the override, else the app choice (`None` = Automatic for the active theme).
    pub fn effective_scheme(&self, base: Option<Scheme>) -> Option<Scheme> {
        self.scheme.or(base)
    }

    /// Keyword highlighting: the live override, else the session/app setting.
    pub fn effective_highlight(&self, base: Option<bool>) -> Option<bool> {
        self.highlight.or(base)
    }

    /// Short summary for the pane menu header.
    pub fn summary(&self) -> String {
        if self.is_default() {
            return "Following app and session settings".to_string();
        }
        let mut parts = Vec::new();
        if let Some(size) = self.font_size {
            parts.push(format!("font {size} pt"));
        }
        if let Some(c) = self.charset {
            parts.push(format!("charset {}", charset_name(c)));
        }
        if let Some(s) = self.scheme {
            parts.push(format!("colours {}", s.name()));
        }
        if let Some(h) = self.highlight {
            parts.push(format!("highlight {}", if h { "on" } else { "off" }));
        }
        if self.read_only {
            parts.push("read-only".to_string());
        }
        parts.join(" · ")
    }
}

pub fn charset_name(c: Charset) -> &'static str {
    match c {
        Charset::Iso8859_1 => "ISO-8859-1",
        Charset::Cp437 => "CP437",
        Charset::Cp1252 => "CP1252",
    }
}

/// Map a session charset to the terminal's decoder.
pub fn terminal_charset(c: Charset) -> myterm_terminal::Charset {
    match c {
        Charset::Iso8859_1 => myterm_terminal::Charset::Iso8859_1,
        Charset::Cp437 => myterm_terminal::Charset::Cp437,
        Charset::Cp1252 => myterm_terminal::Charset::Cp1252,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_follow_app_and_session_settings() {
        let o = PaneOverrides::default();
        assert!(o.is_default());
        assert_eq!(o.effective_size(13.0, 0.0), 13.0);
        assert_eq!(o.effective_charset(Charset::Iso8859_1), Charset::Iso8859_1);
        assert_eq!(o.effective_scheme(None), None);
        assert_eq!(o.effective_scheme(Some(Scheme::Night)), Some(Scheme::Night));
        assert_eq!(o.effective_highlight(None), None);
        assert_eq!(o.effective_highlight(Some(true)), Some(true));
        assert!(!o.read_only);
        assert_eq!(o.summary(), "Following app and session settings");
    }

    #[test]
    fn overrides_win_and_size_is_clamped() {
        let o = PaneOverrides {
            font_size: Some(16.0),
            charset: Some(Charset::Cp437),
            scheme: Some(Scheme::Slate),
            highlight: Some(false),
            read_only: true,
        };
        assert!(!o.is_default());
        assert_eq!(o.effective_size(13.0, 0.0), 16.0);
        assert_eq!(o.effective_size(13.0, 2.0), 18.0);
        assert_eq!(
            o.effective_size(13.0, -100.0),
            crate::theme::size::TERMINAL_FONT_MIN
        );
        assert_eq!(o.effective_charset(Charset::Iso8859_1), Charset::Cp437);
        assert_eq!(o.effective_scheme(Some(Scheme::Night)), Some(Scheme::Slate));
        assert_eq!(o.effective_highlight(Some(true)), Some(false));
        let s = o.summary();
        assert!(s.contains("font 16 pt"), "{s}");
        assert!(s.contains("charset CP437"), "{s}");
        assert!(s.contains("colours MyTerm Slate"), "{s}");
        assert!(s.contains("highlight off"), "{s}");
        assert!(s.contains("read-only"), "{s}");
    }

    #[test]
    fn reset_clears_every_override() {
        let mut o = PaneOverrides {
            font_size: Some(20.0),
            charset: Some(Charset::Cp1252),
            scheme: Some(Scheme::Sand),
            highlight: Some(true),
            read_only: true,
        };
        o.reset();
        assert!(o.is_default());
        assert_eq!(
            charset_name(o.effective_charset(Charset::Iso8859_1)),
            "ISO-8859-1"
        );
    }

    #[test]
    fn charset_names_and_decoder_mapping() {
        assert_eq!(charset_name(Charset::Iso8859_1), "ISO-8859-1");
        assert_eq!(charset_name(Charset::Cp437), "CP437");
        assert_eq!(charset_name(Charset::Cp1252), "CP1252");
        assert!(matches!(
            terminal_charset(Charset::Cp437),
            myterm_terminal::Charset::Cp437
        ));
        for scheme in Scheme::ALL {
            assert!(!scheme.name().is_empty());
        }
    }
}
