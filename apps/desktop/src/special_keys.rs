//! TERM-016 acceptance 1: the Special keys menu.
//!
//! Each row is one key the terminal can send on its own (keys a laptop or a non-US layout may lack) with the exact
//! bytes it writes to the session under the pane's current settings, shown beside the label. The bytes come from the
//! same [`keys::to_bytes`] encoder typing the key uses, so the menu can never disagree with the keyboard: Backspace
//! follows the session's Backspace setting, Delete its Delete setting, arrows/Home/End the current cursor-key mode
//! (DECCKM / keypad application), and the F-keys the xterm table. The last row is Break, which describes what it
//! sends on the pane's transport instead of bytes (SSH `"break"` channel request, telnet IAC BRK, serial BREAK).
//!
//! Pure so every entry's bytes and the menu columns are unit-tested without a window.

use crate::keys::{KeySettings, Mods, to_bytes};

/// What Break sends on a pane's transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BreakOn {
    /// Built-in-engine SSH: the RFC 4254 section 6.5 `"break"` channel request, `ms` long.
    Ssh { ms: u64 },
    /// Telnet: the IAC BRK command (FF F3).
    Telnet,
    /// A serial port: the line held in BREAK for `ms`.
    Serial { ms: u64 },
    /// The pane's transport has no BREAK (local shell, mosh, system OpenSSH).
    Unavailable,
}

impl BreakOn {
    /// What the Break row shows in place of bytes.
    pub fn description(self) -> String {
        match self {
            BreakOn::Ssh { ms } => format!("SSH \"break\" request, {ms} ms"),
            BreakOn::Telnet => "telnet IAC BRK (FF F3)".to_string(),
            BreakOn::Serial { ms } => format!("serial line BREAK, {ms} ms"),
            BreakOn::Unavailable => "not available on this session".to_string(),
        }
    }

    pub fn available(self) -> bool {
        !matches!(self, BreakOn::Unavailable)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Sends [`Row::bytes`] to the session.
    Bytes,
    /// Sends a BREAK through the session's transport.
    Break,
}

/// One row of the Special keys menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Unique element id (`sk-…`), also the GPUI focus id of the row.
    pub id: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    /// The bytes sent on click (empty for [`Kind::Break`]).
    pub bytes: Vec<u8>,
    /// How the payload reads in the menu: hex byte pairs, or what Break sends.
    pub shown: String,
}

impl Row {
    pub fn clickable(&self) -> bool {
        match self.kind {
            Kind::Bytes => true,
            Kind::Break => !self.shown.starts_with("not available"),
        }
    }
}

/// `bytes` as uppercase two-digit hex pairs separated by spaces, e.g. `1B 5B 41`.
pub fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 3);
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(&format!("{b:02X}"));
    }
    out
}

const NONE: Mods = Mods {
    ctrl: false,
    alt: false,
    shift: false,
};

fn row(id: &'static str, label: &'static str, key: &str, m: Mods, ks: KeySettings) -> Row {
    let bytes = to_bytes(key, None, m, ks, false)
        .unwrap_or_else(|| panic!("special key {label} must encode"));
    Row {
        id,
        label,
        kind: Kind::Bytes,
        shown: hex(&bytes),
        bytes,
    }
}

/// The Special keys menu's two columns: navigation/editing keys and Break on the left, function and control keys
/// on the right. The bytes are encoded for `ks`, the pane's live settings.
pub fn columns(ks: KeySettings, break_on: BreakOn) -> (Vec<Row>, Vec<Row>) {
    let ctrl = Mods { ctrl: true, ..NONE };
    let shift = Mods {
        shift: true,
        ..NONE
    };
    let left = vec![
        row("sk-esc", "Esc", "escape", NONE, ks),
        row("sk-tab", "Tab", "tab", NONE, ks),
        row("sk-backtab", "Shift+Tab", "tab", shift, ks),
        row("sk-bs", "Backspace", "backspace", NONE, ks),
        row("sk-enter", "Enter", "enter", NONE, ks),
        row("sk-del", "Delete", "delete", NONE, ks),
        row("sk-ins", "Insert", "insert", NONE, ks),
        row("sk-home", "Home", "home", NONE, ks),
        row("sk-end", "End", "end", NONE, ks),
        row("sk-pgup", "Page Up", "pageup", NONE, ks),
        row("sk-pgdn", "Page Down", "pagedown", NONE, ks),
        row("sk-up", "Up", "up", NONE, ks),
        row("sk-down", "Down", "down", NONE, ks),
        row("sk-left", "Left", "left", NONE, ks),
        row("sk-right", "Right", "right", NONE, ks),
        Row {
            id: "sk-break",
            label: "Break",
            kind: Kind::Break,
            bytes: Vec::new(),
            shown: break_on.description(),
        },
    ];
    let right = vec![
        row("sk-f1", "F1", "f1", NONE, ks),
        row("sk-f2", "F2", "f2", NONE, ks),
        row("sk-f3", "F3", "f3", NONE, ks),
        row("sk-f4", "F4", "f4", NONE, ks),
        row("sk-f5", "F5", "f5", NONE, ks),
        row("sk-f6", "F6", "f6", NONE, ks),
        row("sk-f7", "F7", "f7", NONE, ks),
        row("sk-f8", "F8", "f8", NONE, ks),
        row("sk-f9", "F9", "f9", NONE, ks),
        row("sk-f10", "F10", "f10", NONE, ks),
        row("sk-f11", "F11", "f11", NONE, ks),
        row("sk-f12", "F12", "f12", NONE, ks),
        row("sk-ctrl-c", "Ctrl+C", "c", ctrl, ks),
        row("sk-ctrl-d", "Ctrl+D", "d", ctrl, ks),
        row("sk-ctrl-z", "Ctrl+Z", "z", ctrl, ks),
        row("sk-ctrl-bs", "Ctrl+\\", "\\", ctrl, ks),
        row("sk-ctrl-rb", "Ctrl+]", "]", ctrl, ks),
    ];
    (left, right)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find<'a>(rows: &'a [Row], id: &str) -> &'a Row {
        rows.iter().find(|r| r.id == id).expect(id)
    }

    #[test]
    fn every_entry_shows_the_bytes_it_would_send() {
        let ks = KeySettings::default();
        let (left, right) = columns(ks, BreakOn::Ssh { ms: 250 });
        let all: Vec<&Row> = left.iter().chain(&right).collect();
        let mut ids: Vec<&str> = all.iter().map(|r| r.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), all.len(), "ids are unique");
        for r in &all {
            if r.kind == Kind::Bytes {
                assert_eq!(r.shown, hex(&r.bytes), "{}", r.label);
            }
        }
        // The xterm/VT bytes a VT220+ expects.
        assert_eq!(find(&left, "sk-esc").shown, "1B");
        assert_eq!(find(&left, "sk-tab").shown, "09");
        assert_eq!(find(&left, "sk-backtab").shown, "1B 5B 5A");
        assert_eq!(find(&left, "sk-bs").shown, "7F", "DEL by default");
        assert_eq!(find(&left, "sk-enter").shown, "0D");
        assert_eq!(find(&left, "sk-del").shown, "1B 5B 33 7E");
        assert_eq!(find(&left, "sk-ins").shown, "1B 5B 32 7E");
        assert_eq!(
            find(&left, "sk-home").shown,
            "1B 5B 48",
            "CSI H: normal cursor keys"
        );
        assert_eq!(find(&left, "sk-end").shown, "1B 5B 46");
        assert_eq!(find(&left, "sk-pgup").shown, "1B 5B 35 7E");
        assert_eq!(find(&left, "sk-pgdn").shown, "1B 5B 36 7E");
        assert_eq!(find(&left, "sk-up").shown, "1B 5B 41");
        assert_eq!(find(&left, "sk-down").shown, "1B 5B 42");
        assert_eq!(find(&left, "sk-left").shown, "1B 5B 44");
        assert_eq!(find(&left, "sk-right").shown, "1B 5B 43");
        assert_eq!(find(&right, "sk-f1").shown, "1B 4F 50");
        assert_eq!(find(&right, "sk-f4").shown, "1B 4F 53");
        assert_eq!(find(&right, "sk-f5").shown, "1B 5B 31 35 7E");
        assert_eq!(find(&right, "sk-f12").shown, "1B 5B 32 34 7E");
        assert_eq!(find(&right, "sk-ctrl-c").shown, "03");
        assert_eq!(find(&right, "sk-ctrl-d").shown, "04");
        assert_eq!(find(&right, "sk-ctrl-z").shown, "1A");
        assert_eq!(find(&right, "sk-ctrl-bs").shown, "1C");
        assert_eq!(find(&right, "sk-ctrl-rb").shown, "1D");
    }

    #[test]
    fn settings_and_modes_change_the_shown_bytes_like_typing() {
        let bs = KeySettings {
            backspace_bs: true,
            delete_del: true,
            ..Default::default()
        };
        let (left, right) = columns(bs, BreakOn::Telnet);
        assert_eq!(find(&left, "sk-bs").shown, "08");
        assert_eq!(find(&left, "sk-del").shown, "7F");
        assert_eq!(find(&right, "sk-f1").shown, "1B 4F 50");

        // DECCKM or keypad application: arrows/Home/End go SS3; text/keys don't change.
        for ks in [
            KeySettings {
                app_cursor: true,
                ..Default::default()
            },
            KeySettings {
                keypad_application: true,
                ..Default::default()
            },
        ] {
            let (left, _) = columns(ks, BreakOn::Telnet);
            assert_eq!(find(&left, "sk-up").shown, "1B 4F 41");
            assert_eq!(find(&left, "sk-home").shown, "1B 4F 48");
            assert_eq!(find(&left, "sk-end").shown, "1B 4F 46");
            // PgUp is always a CSI tilde sequence (not part of the cursor-key set).
            assert_eq!(find(&left, "sk-pgup").shown, "1B 5B 35 7E");
            assert_eq!(find(&left, "sk-esc").shown, "1B");
        }
    }

    #[test]
    fn break_row_describes_the_transport_and_is_clickable_only_when_available() {
        let ks = KeySettings::default();
        let (left, _) = columns(ks, BreakOn::Ssh { ms: 250 });
        let b = find(&left, "sk-break");
        assert_eq!(b.kind, Kind::Break);
        assert!(b.bytes.is_empty());
        assert_eq!(b.shown, "SSH \"break\" request, 250 ms");
        assert!(b.clickable());

        let (left, _) = columns(ks, BreakOn::Telnet);
        let b = find(&left, "sk-break");
        assert_eq!(b.shown, "telnet IAC BRK (FF F3)");
        assert!(b.clickable());

        let (left, _) = columns(ks, BreakOn::Serial { ms: 500 });
        let b = find(&left, "sk-break");
        assert_eq!(b.shown, "serial line BREAK, 500 ms");
        assert!(b.clickable());

        let (left, _) = columns(ks, BreakOn::Unavailable);
        let b = find(&left, "sk-break");
        assert_eq!(b.shown, "not available on this session");
        assert!(!b.clickable());
    }
}
