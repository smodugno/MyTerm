//! SSH-108: opt-in auto-reattach to a named remote tmux or screen session.
//!
//! A saved SSH session can name one multiplexer session; on connect (including a reconnect, which goes through the
//! same [`crate::Entry`] to target path) the remote command attaches to it, or starts it when it does not exist:
//! `exec tmux new-session -A -s <name>` or `exec screen -R <name>`. The name is restricted to letters, digits and
//! `. _ -`, so it is safe inside that remote shell command without any quoting. PROD sessions never auto-reattach:
//! a PROD session with this option is refused at connect time, and a session with both a remote command and
//! auto-reattach is refused too (the user must choose one).

use serde::{Deserialize, Serialize};

/// The terminal multiplexer to reattach to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Multiplexer {
    Tmux,
    Screen,
}

impl Multiplexer {
    pub fn name(self) -> &'static str {
        match self {
            Multiplexer::Tmux => "tmux",
            Multiplexer::Screen => "screen",
        }
    }
}

/// A named remote multiplexer session (stored on the session under `ssh.reattach`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reattach {
    pub multiplexer: Multiplexer,
    pub name: String,
}

/// A multiplexer session name: 1–64 characters from `A–Z a–z 0–9 . _ -`, not starting with `-` (so it can never be
/// read as an option). Safe unquoted in the remote shell command built by [`Reattach::command`].
pub fn valid_session_name(name: &str) -> bool {
    let b = name.as_bytes();
    (1..=64).contains(&b.len())
        && !name.starts_with('-')
        && b.iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
}

impl Reattach {
    pub fn validate(&self) -> Result<(), String> {
        if valid_session_name(&self.name) {
            Ok(())
        } else {
            Err(format!(
                "invalid {} session name `{}`: 1–64 letters, digits or . _ -, not starting with -",
                self.multiplexer.name(),
                self.name.escape_debug()
            ))
        }
    }

    /// The remote command that attaches to the named session or starts it when it does not exist.
    pub fn command(&self) -> Result<String, String> {
        self.validate()?;
        Ok(match self.multiplexer {
            Multiplexer::Tmux => format!("exec tmux new-session -A -s {}", self.name),
            Multiplexer::Screen => format!("exec screen -R {}", self.name),
        })
    }

    /// Short label for the editor and the identity strip.
    pub fn summary(&self) -> String {
        format!("reattach {} {}", self.multiplexer.name(), self.name)
    }
}

/// The remote command a session connects with: the session's own (already expanded) remote command, or the
/// auto-reattach command when `ssh.reattach` is set. A PROD session with auto-reattach, or a session with both a
/// remote command and auto-reattach, is refused.
pub fn resolve_remote_command(
    e: &crate::Entry,
    expanded_remote: Option<String>,
) -> Result<Option<String>, String> {
    let Some(r) = &e.ssh.reattach else {
        return Ok(expanded_remote);
    };
    if e.is_prod() {
        return Err(
            "auto-reattach to tmux/screen is never used on a PROD session: remove auto-reattach or the PROD environment"
                .into(),
        );
    }
    if expanded_remote.is_some() {
        return Err(
            "choose either a remote command or auto-reattach to tmux/screen, not both".into(),
        );
    }
    r.command().map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(mux: Multiplexer, name: &str) -> crate::Entry {
        let mut e = crate::entry("web-1", "192.0.2.10", Some("ops"), None);
        e.ssh.reattach = Some(Box::new(Reattach {
            multiplexer: mux,
            name: name.to_string(),
        }));
        e
    }

    #[test]
    fn valid_names_are_letters_digits_dot_underscore_dash() {
        for ok in ["work", "my-session_1.2", "A", "x".repeat(64).as_str()] {
            assert!(valid_session_name(ok), "{ok:?}");
        }
        for bad in [
            "",
            "-oops",
            "has space",
            "a;b",
            "a/b",
            "$(id)",
            "a`b`",
            "è",
            &"x".repeat(65),
        ] {
            assert!(!valid_session_name(bad), "{bad:?}");
        }
    }

    #[test]
    fn tmux_and_screen_commands_attach_or_create() {
        let tmux = entry(Multiplexer::Tmux, "work");
        assert_eq!(
            resolve_remote_command(&tmux, None).expect("ok").as_deref(),
            Some("exec tmux new-session -A -s work")
        );
        let screen = entry(Multiplexer::Screen, "logs_2");
        assert_eq!(
            resolve_remote_command(&screen, None)
                .expect("ok")
                .as_deref(),
            Some("exec screen -R logs_2")
        );
        assert_eq!(
            screen.ssh.reattach.as_ref().unwrap().summary(),
            "reattach screen logs_2"
        );
    }

    #[test]
    fn invalid_name_is_refused_by_command_and_resolve() {
        let bad = entry(Multiplexer::Tmux, "bad name");
        assert!(bad.ssh.reattach.as_ref().unwrap().command().is_err());
        assert!(resolve_remote_command(&bad, None).is_err());
    }

    #[test]
    fn prod_sessions_never_auto_reattach() {
        let mut e = entry(Multiplexer::Tmux, "work");
        e.environment = Some("prod".into());
        let err = resolve_remote_command(&e, None).expect_err("PROD refused");
        assert!(err.contains("PROD"), "{err}");
        e.environment = Some("production".into());
        assert!(resolve_remote_command(&e, None).is_err());
        // A non-PROD session is fine.
        e.environment = Some("staging".into());
        assert!(resolve_remote_command(&e, None).is_ok());
    }

    #[test]
    fn remote_command_and_reattach_together_are_refused() {
        let e = entry(Multiplexer::Tmux, "work");
        let err = resolve_remote_command(&e, Some("sudo -i".into())).expect_err("both refused");
        assert!(err.contains("not both"), "{err}");
        // No reattach: the remote command passes through unchanged (None stays None).
        let mut plain = crate::entry("web-2", "192.0.2.11", Some("ops"), None);
        assert_eq!(
            resolve_remote_command(&plain, Some("uptime".into())).unwrap(),
            Some("uptime".into())
        );
        assert_eq!(resolve_remote_command(&plain, None).unwrap(), None);
        plain.ssh.reattach = None;
        assert_eq!(resolve_remote_command(&plain, None).unwrap(), None);
    }

    #[test]
    fn reattach_round_trips_in_the_session_toml_and_is_omitted_when_unset() {
        let e = entry(Multiplexer::Screen, "ops-1");
        let text = toml::to_string(&e).expect("serialize");
        assert!(text.contains("[ssh.reattach]"), "{text}");
        assert!(text.contains("multiplexer = \"screen\""), "{text}");
        assert!(text.contains("name = \"ops-1\""), "{text}");
        let back: crate::Entry = toml::from_str(&text).expect("parse");
        assert_eq!(back.ssh.reattach, e.ssh.reattach);
        let plain = crate::entry("web-2", "192.0.2.11", Some("ops"), None);
        let text = toml::to_string(&plain).expect("serialize");
        assert!(!text.contains("reattach"), "{text}");
        let back: crate::Entry = toml::from_str(&text).expect("parse");
        assert_eq!(back.ssh.reattach, None);
        // Unknown fields inside reattach are refused (typo protection).
        let bad = "multiplexer = \"tmux\"\nname = \"x\"\nextra = 1\n";
        assert!(toml::from_str::<Reattach>(bad).is_err());
    }
}
