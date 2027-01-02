//! Deterministic expansion of the session field variables (SESS-109).
//!
//! `${local_user}`, `${session}`, `${host}`, `${user}` and `${port}` come from the session/connection context;
//! `${env:VAR}` reads the process environment. An unknown name or a missing `${env:VAR}` expands to the empty
//! string (a visible, deterministic result, never a silent fallback to another value). An unclosed `${` is kept
//! as text. The expansion is pure: it takes every value and never reads the clock, the network or the filesystem,
//! so the same input and context always produce the same output (no time/PID/random in a variable).

use std::collections::HashMap;

use crate::Entry;

/// The values a session field can expand. Every string is borrowed; only the result allocates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fields<'a> {
    /// The OS user running MyTerm (`${local_user}`).
    pub local_user: &'a str,
    /// The session name (`${session}`).
    pub session: &'a str,
    /// The session host (`${host}`).
    pub host: &'a str,
    /// The session user, or empty when it uses the local user (`${user}`).
    pub user: &'a str,
    /// The port, defaulting to 22 for SSH when the session has none (`${port}`).
    pub port: u16,
    /// The process environment for `${env:VAR}` (`${env:...}`).
    pub env: &'a HashMap<String, String>,
    /// SESS-116: custom fields for `${field:KEY}` (`${field:...}`); absent = every field is empty.
    pub field_values: Option<&'a std::collections::BTreeMap<String, String>>,
}

impl<'a> Fields<'a> {
    pub fn new(
        local_user: &'a str,
        session: &'a str,
        host: &'a str,
        user: &'a str,
        port: u16,
        env: &'a HashMap<String, String>,
    ) -> Self {
        Self {
            local_user,
            session,
            host,
            user,
            port,
            env,
            field_values: None,
        }
    }

    /// Adds the session's custom fields (own plus folder-inherited) for `${field:KEY}` expansion (SESS-116).
    pub fn with_fields(mut self, fields: &'a std::collections::BTreeMap<String, String>) -> Self {
        self.field_values = Some(fields);
        self
    }

    /// The fields of a saved session: its name/host/user/port (SSH port 22 when none) and the given local user
    /// and environment. For a local shell or another transport, pass empty host/user and port 0 explicitly with
    /// [`Fields::new`] instead.
    pub fn for_entry(
        e: &'a Entry,
        local_user: Option<&'a str>,
        env: &'a HashMap<String, String>,
    ) -> Fields<'a> {
        Self {
            local_user: local_user.unwrap_or(""),
            session: &e.name,
            host: &e.host,
            user: e.user.as_deref().unwrap_or(""),
            port: e.port.unwrap_or(22),
            env,
            field_values: Some(&e.fields),
        }
    }
}

/// Expands every `${...}` in `template` with `f`. Unknown names and missing `${env:VAR}` become empty; an
/// unclosed `${` is copied literally. Other text, including braces that are not `${...}`, is unchanged.
pub fn expand(template: &str, f: &Fields<'_>) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        match after.find('}') {
            Some(end) => {
                out.push_str(&resolve(&after[..end], f));
                rest = &after[end + 1..];
            }
            None => {
                out.push_str("${");
                out.push_str(after);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

fn resolve(name: &str, f: &Fields<'_>) -> String {
    if let Some(var) = name.strip_prefix("env:") {
        return f.env.get(var).cloned().unwrap_or_default();
    }
    if let Some(key) = name.strip_prefix("field:") {
        return f
            .field_values
            .and_then(|m| m.get(key))
            .cloned()
            .unwrap_or_default();
    }
    match name {
        "local_user" => f.local_user.to_string(),
        "session" => f.session.to_string(),
        "host" => f.host.to_string(),
        "user" => f.user.to_string(),
        "port" => f.port.to_string(),
        _ => String::new(),
    }
}

/// Expands a template with the fields of `e` and the process environment (the common case for a saved session).
pub fn expand_entry(template: &str, e: &Entry, local_user: Option<&str>) -> String {
    let env: HashMap<String, String> = std::env::vars().collect();
    let f = Fields::for_entry(e, local_user, &env);
    expand(template, &f)
}

/// Expands a template with the process environment (for app-level settings that have no session context).
pub fn expand_process(
    template: &str,
    local_user: &str,
    session: &str,
    env: &HashMap<String, String>,
) -> String {
    let f = Fields::new(local_user, session, "", "", 0, env);
    expand(template, &f)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields<'a>(
        local_user: &'a str,
        session: &'a str,
        host: &'a str,
        user: &'a str,
        port: u16,
        env: &'a HashMap<String, String>,
    ) -> Fields<'a> {
        Fields::new(local_user, session, host, user, port, env)
    }

    #[test]
    fn expands_every_documented_variable() {
        let env = HashMap::new();
        let f = fields("alice", "web-1", "203.0.113.9", "deploy", 2222, &env);
        assert_eq!(
            expand("${local_user}/${session}/${host}/${user}/${port}", &f),
            "alice/web-1/203.0.113.9/deploy/2222"
        );
    }

    #[test]
    fn reads_env_variables_and_missing_ones_as_empty() {
        let mut env = HashMap::new();
        env.insert("LOGDIR".to_string(), "/tmp/myterm".to_string());
        env.insert("EMPTY".to_string(), String::new());
        let f = fields("u", "s", "h", "u", 22, &env);
        assert_eq!(
            expand("${env:LOGDIR}/${env:MISSING}/${env:EMPTY}", &f),
            "/tmp/myterm//"
        );
        assert_eq!(expand("${env:}", &f), "");
    }

    #[test]
    fn unknown_names_expand_to_empty() {
        let env = HashMap::new();
        let f = fields("u", "s", "h", "u", 22, &env);
        assert_eq!(expand("${nope}/${env:NOPE}", &f), "/");
        assert_eq!(expand("${}", &f), "");
    }

    #[test]
    fn an_unclosed_variable_is_kept_as_text() {
        let env = HashMap::new();
        let f = fields("u", "s", "h", "u", 22, &env);
        assert_eq!(expand("log${host", &f), "log${host");
        assert_eq!(expand("a${host}b", &f), "ahb");
    }

    #[test]
    fn expansion_is_deterministic_and_preserves_other_text() {
        let mut env = HashMap::new();
        env.insert("A".to_string(), "1".to_string());
        let f = fields("u", "s", "h", "u", 22, &env);
        let once = expand(
            "x ${env:A} y ${local_user} z {not-a-variable} $${env:A}",
            &f,
        );
        let twice = expand(
            "x ${env:A} y ${local_user} z {not-a-variable} $${env:A}",
            &f,
        );
        assert_eq!(once, twice);
        assert_eq!(once, "x 1 y u z {not-a-variable} $1");
        // Braces that are not a variable start are untouched.
        assert_eq!(expand("{host} ${host}", &f), "{host} h");
    }

    #[test]
    fn for_entry_fills_the_session_values_and_defaults_the_port() {
        let e = Entry {
            id: "i".into(),
            name: "db".into(),
            host: "db.local".into(),
            user: Some("admin".into()),
            port: Some(2200),
            ..Default::default()
        };
        let env = HashMap::new();
        let f = Fields::for_entry(&e, Some("me"), &env);
        assert_eq!(
            expand("${session}/${host}/${user}/${port}/${local_user}", &f),
            "db/db.local/admin/2200/me"
        );
        let no_port = Entry {
            id: "j".into(),
            name: "db".into(),
            host: "h".into(),
            ..Default::default()
        };
        let f2 = Fields::for_entry(&no_port, None, &env);
        assert_eq!(f2.port, 22);
        assert_eq!(f2.user, "");
        assert_eq!(f2.local_user, "");
    }

    #[test]
    fn field_variables_expand_from_custom_fields_and_missing_ones_are_empty() {
        let env = HashMap::new();
        let mut map = std::collections::BTreeMap::new();
        map.insert("site".to_string(), "DC-East".to_string());
        map.insert("rack".to_string(), "B7".to_string());
        let f = fields("alice", "web-1", "203.0.113.9", "deploy", 22, &env).with_fields(&map);
        assert_eq!(
            expand("${field:site}/${field:rack}/${field:nope}/${session}", &f),
            "DC-East/B7//web-1"
        );
        // Without fields every ${field:...} is empty, never an error.
        let plain = fields("alice", "web-1", "203.0.113.9", "deploy", 22, &env);
        assert_eq!(expand("x${field:site}y", &plain), "xy");
        // for_entry reads the session's own fields.
        let mut e = Entry {
            id: "s1".into(),
            name: "web-1".into(),
            host: "h".into(),
            ..Default::default()
        };
        e.fields.insert("vendor".to_string(), "ACME".to_string());
        let fe = Fields::for_entry(&e, None, &env);
        assert_eq!(expand("${field:vendor}", &fe), "ACME");
    }

    #[test]
    fn expand_process_uses_the_given_context() {
        let mut env = HashMap::new();
        env.insert("HOME_DIR".to_string(), "/home/me".to_string());
        assert_eq!(
            expand_process("${env:HOME_DIR}/logs", "me", "s", &env),
            "/home/me/logs"
        );
        assert_eq!(expand_process("${session}", "me", "s", &env), "s");
    }
}
