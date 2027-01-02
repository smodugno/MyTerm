//! AUTO-101: output triggers — regex rules on terminal output with highlight / notify / mark actions and an
//! opt-in "send text" action.
//!
//! Rules live in the local profile (`output-triggers.toml`), never in shared session files. A rule has a unique
//! name, a regular expression (at most 256 characters, compiled and checked when saved) and one action:
//! highlight, notify, mark or send text. "Send text" is opt-in (`send_opt_in = true`), never runs on a PROD
//! session, is always literal (no variables, no credential substitution) and refuses secret-looking text; the
//! engine never records, echoes or reads credentials. Matching is pure so the rule engine is testable without a
//! terminal.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Most rules in the file.
pub const MAX_RULES: usize = 32;
/// Longest rule name, in characters.
pub const MAX_NAME_CHARS: usize = 48;
/// Longest pattern, in characters.
pub const MAX_PATTERN_CHARS: usize = 256;
/// Longest literal send text, in characters.
pub const MAX_SEND_CHARS: usize = 200;

/// What a matching line does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TriggerAction {
    Highlight,
    Notify,
    Mark,
    SendText,
}

impl TriggerAction {
    pub fn name(self) -> &'static str {
        match self {
            TriggerAction::Highlight => "highlight",
            TriggerAction::Notify => "notify",
            TriggerAction::Mark => "mark",
            TriggerAction::SendText => "send text",
        }
    }
}

/// One output trigger rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputTrigger {
    pub name: String,
    pub pattern: String,
    pub action: TriggerAction,
    /// Literal text written to the session for `send_text`; refused when it looks like a secret.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_text: Option<String>,
    /// Explicit opt-in for `send_text`: a rule without it is refused, and never sends.
    #[serde(default, skip_serializing_if = "is_false")]
    pub send_opt_in: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn secret_word(s: &str) -> bool {
    let upper = s.to_ascii_uppercase();
    [
        "PASSWORD",
        "PASSWD",
        "SECRET",
        "TOKEN",
        "API_KEY",
        "APIKEY",
        "PRIVATE KEY",
        "BEGIN RSA",
        "BEGIN OPENSSH",
    ]
    .iter()
    .any(|w| upper.contains(w))
}

impl OutputTrigger {
    pub fn validate(&self) -> Result<(), String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("a trigger needs a name".into());
        }
        if name.chars().count() > MAX_NAME_CHARS {
            return Err(format!(
                "the trigger name is too long (at most {MAX_NAME_CHARS} characters)"
            ));
        }
        if name.chars().any(char::is_control) {
            return Err("the trigger name must be one line of text".into());
        }
        let pat = &self.pattern;
        if pat.is_empty() {
            return Err("the pattern can't be empty".into());
        }
        if pat.chars().count() > MAX_PATTERN_CHARS {
            return Err(format!(
                "the pattern is too long (at most {MAX_PATTERN_CHARS} characters)"
            ));
        }
        if pat.chars().any(char::is_control) {
            return Err("the pattern must be one line of text".into());
        }
        regex::Regex::new(pat).map_err(|e| format!("invalid regular expression: {e}"))?;
        match self.action {
            TriggerAction::SendText => {
                let Some(text) = self.send_text.as_deref() else {
                    return Err("send text needs a text to send".into());
                };
                if text.is_empty() {
                    return Err("send text can't be empty".into());
                }
                if text.chars().count() > MAX_SEND_CHARS {
                    return Err(format!(
                        "the send text is too long (at most {MAX_SEND_CHARS} characters)"
                    ));
                }
                // One optional trailing Enter (CR, LF or CRLF) is fine; any other control character or an
                // embedded newline is refused, so a trigger can never send two commands at once.
                let body = text
                    .strip_suffix("\r\n")
                    .or_else(|| text.strip_suffix('\n'))
                    .or_else(|| text.strip_suffix('\r'))
                    .unwrap_or(text);
                if body.chars().any(char::is_control) {
                    return Err("the send text has control characters or more than one line".into());
                }
                if text.contains("${") || text.contains('$') {
                    return Err(
                        "the send text is literal: variables and credentials are never substituted"
                            .into(),
                    );
                }
                if secret_word(text) {
                    return Err(
                        "the send text looks like a credential: triggers never send passwords, tokens or keys"
                            .into(),
                    );
                }
                if !self.send_opt_in {
                    return Err(
                        "send text is opt-in: set send_opt_in = true to allow this rule to write to the session"
                            .into(),
                    );
                }
            }
            _ => {
                if self.send_text.is_some() || self.send_opt_in {
                    return Err(
                        "only a send text trigger can carry send_text or send_opt_in".into(),
                    );
                }
            }
        }
        Ok(())
    }
}

/// A rule that matched a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggerHit {
    pub rule: String,
    pub action: TriggerAction,
    /// For `send_text`: the literal text to write (never on PROD, only when opted in). `None` otherwise.
    pub send: Option<String>,
}

/// All triggers (the contents of `output-triggers.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct TriggerSet {
    #[serde(default, rename = "trigger", skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<OutputTrigger>,
}

impl TriggerSet {
    pub fn get(&self, name: &str) -> Option<&OutputTrigger> {
        let k = name.trim().to_lowercase();
        self.rules
            .iter()
            .find(|r| r.name.trim().to_lowercase() == k)
    }

    pub fn add(&mut self, rule: OutputTrigger) -> Result<(), String> {
        rule.validate()?;
        if self.rules.len() >= MAX_RULES {
            return Err(format!("at most {MAX_RULES} output triggers are allowed"));
        }
        if self.get(&rule.name).is_some() {
            return Err(format!(
                "a trigger named \"{}\" already exists",
                rule.name.trim()
            ));
        }
        let mut r = rule;
        r.name = r.name.trim().to_string();
        self.rules.push(r);
        Ok(())
    }

    pub fn remove(&mut self, name: &str) -> bool {
        let k = name.trim().to_lowercase();
        let before = self.rules.len();
        self.rules.retain(|r| r.name.trim().to_lowercase() != k);
        self.rules.len() != before
    }

    /// Evaluates every rule against one output line. A `send_text` hit is included only when `prod` is false and
    /// the rule is opted in (both are re-checked here, not only at save time); on a PROD session the send is
    /// dropped, the other actions still fire.
    pub fn evaluate(&self, line: &str, prod: bool) -> Vec<TriggerHit> {
        let mut out = Vec::new();
        for rule in &self.rules {
            let Ok(re) = regex::Regex::new(&rule.pattern) else {
                continue;
            };
            if !re.is_match(line) {
                continue;
            }
            match rule.action {
                TriggerAction::SendText => {
                    if prod || !rule.send_opt_in {
                        continue;
                    }
                    let Some(text) = rule.send_text.as_deref() else {
                        continue;
                    };
                    // Defensive: never send a credential-looking or variable text even if the file was hand-edited.
                    if text.is_empty() || text.contains('$') || secret_word(text) {
                        continue;
                    }
                    out.push(TriggerHit {
                        rule: rule.name.clone(),
                        action: rule.action,
                        send: Some(text.to_string()),
                    });
                }
                _ => out.push(TriggerHit {
                    rule: rule.name.clone(),
                    action: rule.action,
                    send: None,
                }),
            }
        }
        out
    }

    /// Short label for a rule: "highlight: error|fatal".
    pub fn summary(rule: &OutputTrigger) -> String {
        format!("{}: {}", rule.action.name(), rule.pattern)
    }
}

/// Where the local output triggers live (`output-triggers.toml` in the data folder).
pub fn path() -> Option<PathBuf> {
    myterm_sessions::data_dir().map(|d| d.join("output-triggers.toml"))
}

pub fn load_from(path: &Path) -> Result<TriggerSet, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(TriggerSet::default()),
        Err(e) => return Err(e.to_string()),
    };
    let set: TriggerSet = toml::from_str(&text).map_err(|e| e.to_string())?;
    if set.rules.len() > MAX_RULES {
        return Err(format!("at most {MAX_RULES} output triggers are allowed"));
    }
    for r in &set.rules {
        r.validate()?;
    }
    let mut seen = std::collections::HashSet::new();
    for r in &set.rules {
        if !seen.insert(r.name.trim().to_lowercase()) {
            return Err(format!("duplicate trigger name \"{}\"", r.name));
        }
    }
    Ok(set)
}

pub fn save_to(set: &TriggerSet, path: &Path) -> Result<(), String> {
    if set.rules.len() > MAX_RULES {
        return Err(format!("at most {MAX_RULES} output triggers are allowed"));
    }
    for r in &set.rules {
        r.validate()?;
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = toml::to_string_pretty(set).map_err(|e| e.to_string())?;
    myterm_paths::store::write_atomic(path, text.as_bytes(), true).map_err(|e| e.to_string())
}

pub fn load() -> TriggerSet {
    match path() {
        Some(p) => load_from(&p).unwrap_or_default(),
        None => TriggerSet::default(),
    }
}

pub fn save(set: &TriggerSet) -> Result<(), String> {
    match path() {
        Some(p) => save_to(set, &p),
        None => Err("No data folder to save output triggers into.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(name: &str, pattern: &str, action: TriggerAction) -> OutputTrigger {
        OutputTrigger {
            name: name.into(),
            pattern: pattern.into(),
            action,
            send_text: None,
            send_opt_in: false,
        }
    }

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "myterm-triggers-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir.join("output-triggers.toml")
    }

    #[test]
    fn validation_checks_names_patterns_and_actions() {
        assert!(
            rule("errors", r"^(ERROR|FATAL)\b", TriggerAction::Highlight)
                .validate()
                .is_ok()
        );
        assert!(rule("", "x", TriggerAction::Mark).validate().is_err());
        assert!(
            rule(
                "x".repeat(MAX_NAME_CHARS + 1).as_str(),
                "x",
                TriggerAction::Mark
            )
            .validate()
            .is_err()
        );
        assert!(rule("empty", "", TriggerAction::Mark).validate().is_err());
        assert!(
            rule(
                "long",
                &"a".repeat(MAX_PATTERN_CHARS + 1),
                TriggerAction::Mark
            )
            .validate()
            .is_err()
        );
        assert!(
            rule("bad regex", "(", TriggerAction::Notify)
                .validate()
                .is_err()
        );
        assert!(
            rule("newline", "a\nb", TriggerAction::Notify)
                .validate()
                .is_err()
        );
        // Non-send actions must not carry send fields.
        let mut wrong = rule("h", "x", TriggerAction::Highlight);
        wrong.send_opt_in = true;
        assert!(wrong.validate().is_err());
        let mut wrong_text = rule("m", "x", TriggerAction::Mark);
        wrong_text.send_text = Some("echo hi".into());
        assert!(wrong_text.validate().is_err());
    }

    #[test]
    fn send_text_must_be_opt_in_literal_and_never_credential_like() {
        let mut r = rule("yes", "Continue?", TriggerAction::SendText);
        r.send_text = Some("yes".into());
        assert!(r.validate().is_err(), "opt-in is required");
        r.send_opt_in = true;
        assert!(r.validate().is_ok());
        // Empty or oversized text is refused.
        r.send_text = Some(String::new());
        assert!(r.validate().is_err());
        r.send_text = Some("x".repeat(MAX_SEND_CHARS + 1));
        assert!(r.validate().is_err());
        // Variables are never substituted.
        for bad in [
            "${session}",
            "$(whoami)",
            "echo $HOME",
            "yes\nrm -rf /",
            "pass\x07word",
        ] {
            r.send_text = Some(bad.into());
            assert!(r.validate().is_err(), "{bad:?}");
        }
        // Credential-looking text is refused.
        for bad in [
            "mypassword",
            "API_TOKEN=abc",
            "-----BEGIN OPENSSH PRIVATE KEY-----",
            "PASSWD",
        ] {
            r.send_text = Some(bad.into());
            assert!(r.validate().is_err(), "{bad:?}");
        }
        r.send_text = Some("yes\r".into());
        assert!(r.validate().is_ok(), "a trailing Enter (CR/LF) is fine");
    }

    #[test]
    fn highlight_notify_mark_rules_match_lines() {
        let mut set = TriggerSet::default();
        set.add(rule(
            "errors",
            r"^(ERROR|FATAL)\b",
            TriggerAction::Highlight,
        ))
        .expect("add");
        set.add(rule("done", "build finished", TriggerAction::Notify))
            .expect("add");
        set.add(rule("panic", "panicked at", TriggerAction::Mark))
            .expect("add");
        let hits = set.evaluate("FATAL: disk full", false);
        assert_eq!(
            hits,
            vec![TriggerHit {
                rule: "errors".into(),
                action: TriggerAction::Highlight,
                send: None
            }]
        );
        assert_eq!(
            set.evaluate("build finished in 3s", false)[0].action,
            TriggerAction::Notify
        );
        assert_eq!(
            set.evaluate("thread panicked at main.rs", false)[0].action,
            TriggerAction::Mark
        );
        assert!(set.evaluate("all good", false).is_empty());
        // Case-sensitive like the pattern says; regex groups and alternation work.
        assert!(set.evaluate("error: lower", false).is_empty());
    }

    #[test]
    fn send_text_is_opt_in_and_never_fires_on_prod() {
        let mut set = TriggerSet::default();
        set.add(rule("auto yes", "Continue\\?", TriggerAction::SendText))
            .expect_err("needs text");
        let mut send = rule("auto yes", "Continue\\?", TriggerAction::SendText);
        send.send_text = Some("yes\r".into());
        send.send_opt_in = true;
        set.add(send).expect("add");
        // Non-PROD: the rule sends its literal text.
        let hits = set.evaluate("Continue? [y/n]", false);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].action, TriggerAction::SendText);
        assert_eq!(hits[0].send.as_deref(), Some("yes\r"));
        // PROD: send is dropped; highlight rules still fire.
        set.add(rule("warn", "WARNING", TriggerAction::Highlight))
            .expect("add");
        let hits = set.evaluate("Continue? WARNING low disk", true);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].rule, "warn");
        assert!(hits.iter().all(|h| h.send.is_none()));
        // Defensive: a hand-built rule with opt-in off never sends.
        let mut set2 = TriggerSet::default();
        set2.rules.push(OutputTrigger {
            name: "sneaky".into(),
            pattern: "go".into(),
            action: TriggerAction::SendText,
            send_text: Some("yes".into()),
            send_opt_in: false,
        });
        assert!(set2.evaluate("go", false).is_empty());
        // Defensive: a hand-edited secret-looking or variable text never sends.
        for bad in ["${session}", "my_password"] {
            let mut s = TriggerSet::default();
            s.rules.push(OutputTrigger {
                name: "bad".into(),
                pattern: "go".into(),
                action: TriggerAction::SendText,
                send_text: Some(bad.into()),
                send_opt_in: true,
            });
            assert!(s.evaluate("go", false).is_empty(), "{bad}");
        }
    }

    #[test]
    fn set_operations_and_file_round_trip() {
        let path = tmp("roundtrip");
        let mut set = TriggerSet::default();
        set.add(rule("errors", "ERROR", TriggerAction::Highlight))
            .expect("add");
        let mut send = rule("auto yes", "Continue\\?", TriggerAction::SendText);
        send.send_text = Some("yes\r".into());
        send.send_opt_in = true;
        set.add(send).expect("add");
        assert!(set.add(rule(" ERRORS ", "x", TriggerAction::Mark)).is_err());
        assert!(set.get("errors").is_some());
        assert_eq!(
            TriggerSet::summary(set.get("errors").unwrap()),
            "highlight: ERROR"
        );
        save_to(&set, &path).expect("save");
        let back = load_from(&path).expect("load");
        assert_eq!(back, set);
        assert!(
            load_from(&tmp("missing"))
                .expect("missing is empty")
                .rules
                .is_empty()
        );
        // Invalid regex, missing opt-in, duplicate names and unknown fields are refused whole.
        for bad in [
            "[[trigger]]\nname = \"a\"\npattern = \"(\"\naction = \"mark\"\n",
            "[[trigger]]\nname = \"a\"\npattern = \"x\"\naction = \"send_text\"\nsend_text = \"yes\"\n",
            "[[trigger]]\nname = \"a\"\npattern = \"x\"\naction = \"mark\"\n[[trigger]]\nname = \"A\"\npattern = \"y\"\naction = \"notify\"\n",
            "[[trigger]]\nname = \"a\"\npattern = \"x\"\naction = \"mark\"\nbogus = 1\n",
        ] {
            std::fs::write(&path, bad).expect("write");
            assert!(load_from(&path).is_err(), "{bad}");
        }
        // Cap of rules.
        let mut many = TriggerSet::default();
        for i in 0..MAX_RULES {
            many.add(rule(&format!("r{i}"), "x", TriggerAction::Mark))
                .expect("add");
        }
        assert!(many.add(rule("extra", "x", TriggerAction::Mark)).is_err());
        assert!(set.remove("errors"));
        assert!(!set.remove("errors"));
    }
}
