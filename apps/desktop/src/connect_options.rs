//! SESS-118: one-off connection overrides ("Connect once") for a saved session.
//!
//! A single connection may override the username, credential, jump host or environment without editing the saved
//! session: the override is applied to a copy of the entry and is never written back to the store. Host-key checks
//! are unchanged (the same `connect::from_entry` path validates the overridden entry), and a PROD session can
//! never have its environment lowered by an override. Empty strings clear a field for that connection.

use myterm_sessions::{Entry, is_prod_env};

/// The four fields a one-off connection can override. `None` keeps the saved value.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ConnectOptions {
    pub user: Option<String>,
    pub credential: Option<String>,
    pub jump: Option<String>,
    pub environment: Option<String>,
}

impl ConnectOptions {
    pub fn is_empty(&self) -> bool {
        self.user.is_none()
            && self.credential.is_none()
            && self.jump.is_none()
            && self.environment.is_none()
    }

    /// The overrides that turn `saved` into `edited`, limited to the four one-off fields (username, credential,
    /// jump host, environment). Fields that did not change are `None`.
    pub fn diff(saved: &Entry, edited: &Entry) -> ConnectOptions {
        let pick = |a: &Option<String>, b: &Option<String>| {
            (a.as_deref().map(str::trim) != b.as_deref().map(str::trim))
                .then(|| b.as_deref().unwrap_or("").trim().to_string())
        };
        ConnectOptions {
            user: pick(&saved.user, &edited.user),
            credential: pick(&saved.credential, &edited.credential),
            jump: pick(&saved.jump, &edited.jump),
            environment: pick(&saved.environment, &edited.environment),
        }
    }

    /// A short line for the banner and the identity note: "user=ops, jump=bastion, env=staging".
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if let Some(u) = &self.user {
            parts.push(if u.is_empty() {
                "user=(none)".to_string()
            } else {
                format!("user={u}")
            });
        }
        if let Some(c) = &self.credential {
            parts.push(if c.is_empty() {
                "credential=(none)".to_string()
            } else {
                format!("credential={c}")
            });
        }
        if let Some(j) = &self.jump {
            parts.push(if j.is_empty() {
                "jump=(none)".to_string()
            } else {
                format!("jump={j}")
            });
        }
        if let Some(e) = &self.environment {
            parts.push(if e.is_empty() {
                "env=(none)".to_string()
            } else {
                format!("env={e}")
            });
        }
        parts.join(", ")
    }

    /// Applies the overrides to a copy of `saved`. The saved entry is never mutated and the caller never writes the
    /// copy back. Refuses an invalid username or jump host, and refuses to lower a PROD session's environment.
    pub fn apply(&self, saved: &Entry) -> Result<Entry, String> {
        let mut out = saved.clone();
        if let Some(u) = &self.user {
            let u = u.trim();
            if u.is_empty() {
                out.user = None;
            } else {
                if !crate::connect::valid_user(u) {
                    return Err(format!("invalid user name `{u}`"));
                }
                out.user = Some(u.to_string());
            }
        }
        if let Some(c) = &self.credential {
            let c = c.trim();
            out.credential = if c.is_empty() {
                None
            } else {
                Some(c.to_string())
            };
        }
        if let Some(j) = &self.jump {
            let j = j.trim();
            if j.is_empty() {
                out.jump = None;
            } else {
                for hop in j.split(',') {
                    crate::connect::parse_destination(hop.trim())
                        .map_err(|m| format!("jump host: {m}"))?;
                }
                out.jump = Some(j.to_string());
            }
        }
        if let Some(e) = &self.environment {
            let e = e.trim();
            let new = if e.is_empty() {
                None
            } else {
                Some(e.to_string())
            };
            if saved.is_prod() && !new.as_deref().is_some_and(is_prod_env) {
                return Err(
                    "a PROD session can't have its environment lowered by a one-off override"
                        .into(),
                );
            }
            out.environment = new;
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved() -> Entry {
        let mut e = myterm_sessions::entry("web-1", "192.0.2.10", Some("ops"), None);
        e.id = "s1".into();
        e.credential = Some("work".into());
        e.jump = Some("bastion".into());
        e.environment = Some("staging".into());
        e
    }

    #[test]
    fn empty_options_keep_every_field() {
        let s = saved();
        let out = ConnectOptions::default().apply(&s).expect("apply");
        assert_eq!(out, s);
        assert!(ConnectOptions::default().is_empty());
    }

    #[test]
    fn overrides_apply_to_a_copy_and_never_touch_the_saved_entry() {
        let s = saved();
        let opts = ConnectOptions {
            user: Some("deploy".into()),
            credential: Some("".into()),
            jump: Some("hop1, hop2".into()),
            environment: Some("lab".into()),
        };
        let out = opts.apply(&s).expect("apply");
        assert_eq!(out.user.as_deref(), Some("deploy"));
        assert_eq!(out.credential, None);
        assert_eq!(out.jump.as_deref(), Some("hop1, hop2"));
        assert_eq!(out.environment.as_deref(), Some("lab"));
        // The saved entry is unchanged.
        assert_eq!(s.user.as_deref(), Some("ops"));
        assert_eq!(s.credential.as_deref(), Some("work"));
        assert_eq!(s.jump.as_deref(), Some("bastion"));
        assert_eq!(s.environment.as_deref(), Some("staging"));
        assert_eq!(
            opts.summary(),
            "user=deploy, credential=(none), jump=hop1, hop2, env=lab"
        );
        // Clearing user and jump works too.
        let clear = ConnectOptions {
            user: Some("".into()),
            jump: Some("".into()),
            ..Default::default()
        };
        let out = clear.apply(&s).expect("apply");
        assert_eq!(out.user, None);
        assert_eq!(out.jump, None);
        assert_eq!(out.credential.as_deref(), Some("work"));
    }

    #[test]
    fn invalid_user_and_jump_are_refused() {
        let s = saved();
        let bad_user = ConnectOptions {
            user: Some("bad user".into()),
            ..Default::default()
        };
        assert!(bad_user.apply(&s).is_err());
        let bad_jump = ConnectOptions {
            jump: Some("a b,hop".into()),
            ..Default::default()
        };
        assert!(bad_jump.apply(&s).is_err());
        let bad_jump2 = ConnectOptions {
            jump: Some("hop:notaport".into()),
            ..Default::default()
        };
        assert!(bad_jump2.apply(&s).is_err());
    }

    #[test]
    fn prod_environment_can_never_be_lowered_by_an_override() {
        let mut s = saved();
        s.environment = Some("prod".into());
        for lower in [
            Some("staging".to_string()),
            Some("".to_string()),
            Some("lab".to_string()),
        ] {
            let opts = ConnectOptions {
                environment: lower,
                ..Default::default()
            };
            let err = opts.apply(&s).expect_err("PROD lowering refused");
            assert!(err.contains("PROD"), "{err}");
        }
        // Keeping PROD or raising a non-PROD session to PROD is allowed.
        let keep = ConnectOptions {
            environment: Some("production".into()),
            ..Default::default()
        };
        assert_eq!(
            keep.apply(&s).expect("keep PROD").environment.as_deref(),
            Some("production")
        );
        let mut lab = saved();
        lab.environment = Some("lab".into());
        let raise = ConnectOptions {
            environment: Some("prod".into()),
            ..Default::default()
        };
        assert_eq!(
            raise.apply(&lab).expect("raise").environment.as_deref(),
            Some("prod")
        );
    }

    #[test]
    fn diff_picks_only_the_changed_one_off_fields() {
        let s = saved();
        let mut edited = s.clone();
        edited.host = "192.0.2.99".into(); // not a one-off field: ignored by the diff
        edited.name = "renamed".into();
        assert!(ConnectOptions::diff(&s, &edited).is_empty());
        edited.user = Some("deploy".into());
        edited.jump = None; // cleared
        edited.environment = Some("lab".into());
        let opts = ConnectOptions::diff(&s, &edited);
        assert_eq!(opts.user.as_deref(), Some("deploy"));
        assert_eq!(opts.credential, None);
        assert_eq!(opts.jump.as_deref(), Some(""));
        assert_eq!(opts.environment.as_deref(), Some("lab"));
        let out = opts.apply(&s).expect("apply");
        assert_eq!(out.user.as_deref(), Some("deploy"));
        assert_eq!(out.jump, None);
        assert_eq!(out.environment.as_deref(), Some("lab"));
        assert_eq!(out.host, "192.0.2.10");
        // Whitespace around a saved value is not a change.
        let mut spaced = s.clone();
        spaced.user = Some("  ops  ".into());
        assert!(ConnectOptions::diff(&s, &spaced).is_empty());
    }
}
