//! SSH-103: per-session locale and environment forwarding.
//!
//! A saved SSH session can ask the server to accept the local locale (`LANG` and the `LC_*` variables) and a small
//! list of custom environment variables. The session stores only names and plain values, never secrets: a name
//! that looks like a password, token or key is refused and values are single-line text without control characters.
//! Names and values are validated when saving/connecting, and the system OpenSSH engine receives them as
//! structured `-o SendEnv=<name>` options plus the custom values in the child environment (no shell). The built-in
//! engine does not send environment variables yet and refuses the option with a clear message.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Most custom variables a session may forward.
pub const MAX_VARS: usize = 32;
/// Longest variable name, in bytes.
pub const MAX_NAME: usize = 64;
/// Longest variable value, in characters.
pub const MAX_VALUE_CHARS: usize = 1024;

/// The locale variables forwarded when `send_locale` is on. `TERM` is always sent by SSH with the PTY request.
pub const LOCALE_VARS: [&str; 2] = ["LANG", "LC_*"];

/// Per-session environment forwarding (stored on the session under `ssh.env_forward`). Absent = off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct EnvForward {
    /// Forward `LANG` and the `LC_*` variables (`-o SendEnv=LANG`, `-o SendEnv=LC_*`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub send_locale: bool,
    /// Custom variables: name -> value. Sorted by name so the saved file and the options are deterministic.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub vars: BTreeMap<String, String>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

impl EnvForward {
    pub fn is_default(&self) -> bool {
        !self.send_locale && self.vars.is_empty()
    }

    /// Validates every custom name and value.
    pub fn validate(&self) -> Result<(), String> {
        if self.vars.len() > MAX_VARS {
            return Err(format!(
                "at most {MAX_VARS} environment variables can be forwarded"
            ));
        }
        for (name, value) in &self.vars {
            validate_name(name)?;
            validate_value(name, value)?;
        }
        Ok(())
    }

    /// The `SendEnv` values for the system OpenSSH engine, in order: the locale patterns when enabled, then each
    /// custom variable name.
    pub fn send_env_values(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.send_locale {
            out.extend(LOCALE_VARS.iter().map(|s| s.to_string()));
        }
        out.extend(self.vars.keys().cloned());
        out
    }

    /// The custom values added to the child environment, so OpenSSH has something to send. Sorted by name.
    pub fn local_env(&self) -> Vec<(String, String)> {
        self.vars
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    /// Short label for the editor/summary.
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if self.send_locale {
            parts.push("locale".to_string());
        }
        parts.extend(self.vars.keys().cloned());
        parts.join(", ")
    }
}

fn is_secret_token(tok: &str) -> bool {
    matches!(
        tok,
        "PASS"
            | "PASSWD"
            | "PASSWORD"
            | "SECRET"
            | "SECRETS"
            | "TOKEN"
            | "KEY"
            | "KEYS"
            | "CRED"
            | "CREDS"
            | "CREDENTIAL"
            | "CREDENTIALS"
    )
}

/// A custom variable name: `[A-Za-z_][A-Za-z0-9_]*`, at most [`MAX_NAME`] bytes, not a reserved name (`TERM`,
/// `LANG`, `LC_*`, `SSH_*`, `PATH`, `HOME`, `LD_*`, `DYLD_*`) and not secret-looking (a `_`-separated part is a
/// password/token/key word).
pub fn valid_env_name(name: &str) -> bool {
    let b = name.as_bytes();
    if !(1..=MAX_NAME).contains(&b.len()) {
        return false;
    }
    if !(b[0].is_ascii_alphabetic() || b[0] == b'_') {
        return false;
    }
    if !b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_') {
        return false;
    }
    let upper = name.to_ascii_uppercase();
    if upper == "TERM"
        || upper == "LANG"
        || upper == "PATH"
        || upper == "HOME"
        || upper.starts_with("LC_")
        || upper.starts_with("SSH_")
        || upper.starts_with("LD_")
        || upper.starts_with("DYLD_")
    {
        return false;
    }
    !upper.split('_').any(is_secret_token)
}

pub fn validate_name(name: &str) -> Result<(), String> {
    if valid_env_name(name) {
        return Ok(());
    }
    let upper = name.to_ascii_uppercase();
    let reason = if upper.split('_').any(is_secret_token) {
        "a secret-looking name can't be forwarded (never put passwords, tokens or keys in a session)"
    } else if upper == "TERM"
        || upper == "LANG"
        || upper == "PATH"
        || upper == "HOME"
        || upper.starts_with("LC_")
        || upper.starts_with("SSH_")
        || upper.starts_with("LD_")
        || upper.starts_with("DYLD_")
    {
        "this name is reserved (use the locale option for LANG/LC_* and leave TERM, PATH, HOME, SSH_*, LD_* alone)"
    } else {
        "use letters, digits and _ only, starting with a letter or _ (at most 64 characters)"
    };
    Err(format!(
        "invalid environment variable name `{}`: {reason}",
        name.escape_debug()
    ))
}

pub fn validate_value(name: &str, value: &str) -> Result<(), String> {
    if value.chars().count() > MAX_VALUE_CHARS {
        return Err(format!(
            "the value of `{name}` is too long (at most {MAX_VALUE_CHARS} characters)"
        ));
    }
    if value.chars().any(|c| c.is_control()) {
        return Err(format!(
            "the value of `{name}` must be one line of text without control characters"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn valid_names_pass_and_bad_or_reserved_or_secret_names_fail() {
        for ok in ["EDITOR", "GIT_PAGER", "_PRIVATE", "APP_ENV2"] {
            assert!(valid_env_name(ok), "{ok}");
            assert!(validate_name(ok).is_ok(), "{ok}");
        }
        for bad in ["", "1ABC", "HAS-DASH", "HAS SPACE", "è", &"A".repeat(65)] {
            assert!(!valid_env_name(bad), "{bad:?}");
        }
        for reserved in [
            "TERM",
            "LANG",
            "LC_ALL",
            "LC_CTYPE",
            "SSH_AUTH_SOCK",
            "PATH",
            "HOME",
            "LD_PRELOAD",
            "DYLD_X",
        ] {
            assert!(!valid_env_name(reserved), "{reserved}");
        }
        for secret in [
            "DB_PASSWORD",
            "API_TOKEN",
            "MY_SECRET",
            "PRIVATE_KEY",
            "AWS_CREDENTIALS",
        ] {
            assert!(!valid_env_name(secret), "{secret}");
            let err = validate_name(secret).unwrap_err();
            assert!(err.contains("secret-looking"), "{err}");
        }
    }

    #[test]
    fn values_must_be_one_line_and_bounded() {
        assert!(validate_value("EDITOR", "vim").is_ok());
        assert!(validate_value("EDITOR", "").is_ok());
        assert!(validate_value("EDITOR", "a\\b \"c\"").is_ok());
        for bad in ["a\nb", "a\rb", "a\tb", "a\u{0}b", "a\u{1b}b"] {
            assert!(validate_value("EDITOR", bad).is_err(), "{bad:?}");
        }
        assert!(validate_value("EDITOR", &"x".repeat(MAX_VALUE_CHARS)).is_ok());
        assert!(validate_value("EDITOR", &"x".repeat(MAX_VALUE_CHARS + 1)).is_err());
    }

    #[test]
    fn send_env_values_and_local_env_are_deterministic() {
        let f = EnvForward {
            send_locale: true,
            vars: vars(&[("EDITOR", "vim"), ("GIT_PAGER", "cat")]),
        };
        assert!(f.validate().is_ok());
        assert_eq!(
            f.send_env_values(),
            vec!["LANG", "LC_*", "EDITOR", "GIT_PAGER"]
        );
        assert_eq!(
            f.local_env(),
            vec![
                ("EDITOR".to_string(), "vim".to_string()),
                ("GIT_PAGER".to_string(), "cat".to_string())
            ]
        );
        assert_eq!(f.summary(), "locale, EDITOR, GIT_PAGER");
        let off = EnvForward::default();
        assert!(off.is_default());
        assert!(off.send_env_values().is_empty());
        assert!(off.local_env().is_empty());
        let only_vars = EnvForward {
            send_locale: false,
            vars: vars(&[("EDITOR", "nano")]),
        };
        assert_eq!(only_vars.send_env_values(), vec!["EDITOR"]);
        let only_locale = EnvForward {
            send_locale: true,
            vars: BTreeMap::new(),
        };
        assert_eq!(only_locale.send_env_values(), vec!["LANG", "LC_*"]);
        assert_eq!(only_locale.summary(), "locale");
    }

    #[test]
    fn too_many_or_invalid_vars_are_refused() {
        let mut many = BTreeMap::new();
        for i in 0..=MAX_VARS {
            many.insert(format!("VAR_{i}"), "x".to_string());
        }
        let f = EnvForward {
            send_locale: false,
            vars: many.clone(),
        };
        assert!(f.validate().is_err());
        many.remove(&format!("VAR_{MAX_VARS}"));
        assert!(
            EnvForward {
                send_locale: false,
                vars: many
            }
            .validate()
            .is_ok()
        );
        let bad = EnvForward {
            send_locale: false,
            vars: vars(&[("API_TOKEN", "x")]),
        };
        assert!(bad.validate().is_err());
        let newline = EnvForward {
            send_locale: false,
            vars: vars(&[("EDITOR", "vi\nrm -rf /")]),
        };
        assert!(newline.validate().is_err());
    }

    #[test]
    fn env_forward_round_trips_in_the_session_toml_and_is_omitted_when_unset() {
        let mut e = crate::entry("web-1", "192.0.2.10", Some("ops"), None);
        let plain = toml::to_string(&e).expect("serialize");
        assert!(!plain.contains("env_forward"), "{plain}");
        let back: crate::Entry = toml::from_str(&plain).expect("parse");
        assert!(back.ssh.env_forward.is_none());
        e.ssh.env_forward = Some(Box::new(EnvForward {
            send_locale: true,
            vars: vars(&[("EDITOR", "vim")]),
        }));
        let text = toml::to_string(&e).expect("serialize");
        assert!(text.contains("[ssh.env_forward]"), "{text}");
        assert!(text.contains("send_locale = true"), "{text}");
        assert!(text.contains("EDITOR = \"vim\""), "{text}");
        let back: crate::Entry = toml::from_str(&text).expect("parse");
        assert_eq!(back.ssh.env_forward, e.ssh.env_forward);
        assert!(toml::from_str::<EnvForward>("unknown = 1\n").is_err());
    }
}
