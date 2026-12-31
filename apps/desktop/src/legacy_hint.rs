//! SSH-015: guided text on the "Couldn't connect" card when the server offers only legacy algorithms.
//!
//! The built-in SSH engine keeps the weak algorithms (SHA-1 KEX and signatures, CBC ciphers, SHA-1 MACs) off
//! unless the saved session opts in. A server that offers only them fails with russh's text
//! `No common <kind> algorithm - ours: [...], theirs: [...]`. This module turns that text into a plain message:
//! why the connection was refused, and which switches to turn on for this host only.

/// Guided text for a failed connection, or `None` when the failure is not a legacy-algorithm refusal.
pub(crate) fn legacy_refusal_hint(category: &str, message: &str) -> Option<String> {
    if category != "protocol" {
        return None;
    }
    let (kind, theirs) = no_common(message)?;
    let mut switches: Vec<&'static str> = Vec::new();
    for name in &theirs {
        if let Some(label) = switch_label(kind, name)
            && !switches.contains(&label)
        {
            switches.push(label);
        }
    }
    if switches.is_empty() {
        return None;
    }
    let list = switches.join(", ");
    Some(format!(
        "MyTerm refused this server because it offers only legacy algorithms, and they stay off until you allow \
         them for this host. To allow them: close this tab, open the session with \"Edit session\" > Advanced, \
         and turn on: {list}. Each switch turns on one weak algorithm for that saved session only; other hosts \
         keep the modern defaults. No password and no key was sent."
    ))
}

/// The algorithm kind (`Kex`, `Key`, `Cipher`, `Mac`, `Compression`) and the server's names, from russh's
/// `No common <kind> algorithm - ours: [...], theirs: [...]` text.
fn no_common(message: &str) -> Option<(&str, Vec<String>)> {
    let rest = message.split("No common ").nth(1)?;
    let (kind, rest) = rest.split_once(" algorithm - ours: ")?;
    let (_, theirs) = rest.split_once(", theirs: [")?;
    let end = theirs.rfind(']')?;
    let names = theirs[..end]
        .split(", ")
        .map(|s| s.trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
        .collect();
    Some((kind, names))
}

/// The session editor switch that enables `name`, as labelled there; `None` when no switch enables it (DSA, for
/// example, is not offered at all).
fn switch_label(kind: &str, name: &str) -> Option<&'static str> {
    match (kind, name) {
        ("Kex", "diffie-hellman-group1-sha1") => Some("diffie-hellman-group1-sha1"),
        ("Kex", "diffie-hellman-group14-sha1") => Some("diffie-hellman-group14-sha1"),
        ("Key", "ssh-rsa") => Some("SHA-1 ssh-rsa host keys"),
        ("Cipher", "aes128-cbc" | "aes192-cbc" | "aes256-cbc" | "3des-cbc") => Some("CBC ciphers"),
        ("Mac", "hmac-sha1" | "hmac-sha1-etm@openssh.com") => Some("SHA-1 MACs"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::legacy_refusal_hint;

    #[test]
    fn kex_refusal_names_the_two_sha1_groups() {
        let message = concat!(
            "db1.lab.example: ssh protocol: No common Kex algorithm - ours: [\"curve25519-sha256\"], ",
            "theirs: [\"diffie-hellman-group14-sha1\", \"diffie-hellman-group1-sha1\"]"
        );
        let hint = legacy_refusal_hint("protocol", message).expect("guided text");
        assert!(hint.contains("refused this server"), "{hint}");
        assert!(hint.contains("Edit session\" > Advanced"), "{hint}");
        assert!(
            hint.contains("turn on: diffie-hellman-group14-sha1, diffie-hellman-group1-sha1"),
            "{hint}"
        );
        assert!(hint.contains("No password and no key was sent."), "{hint}");
    }

    #[test]
    fn host_key_cipher_and_mac_refusals_name_their_switches() {
        let key = concat!(
            "web: ssh protocol: No common Key algorithm - ours: [\"ssh-ed25519\"], ",
            "theirs: [\"ssh-rsa\"]"
        );
        let hint = legacy_refusal_hint("protocol", key).expect("host key text");
        assert!(hint.contains("turn on: SHA-1 ssh-rsa host keys"), "{hint}");
        let cipher = concat!(
            "nas: ssh protocol: No common Cipher algorithm - ours: [\"aes256-gcm@openssh.com\"], ",
            "theirs: [\"aes128-cbc\", \"aes256-cbc\"]"
        );
        let hint = legacy_refusal_hint("protocol", cipher).expect("cipher text");
        assert!(hint.contains("turn on: CBC ciphers"), "{hint}");
        assert_eq!(
            hint.matches("CBC ciphers").count(),
            1,
            "listed once: {hint}"
        );
        let mac = concat!(
            "sw: ssh protocol: No common Mac algorithm - ours: [\"hmac-sha2-256\"], ",
            "theirs: [\"hmac-sha1-etm@openssh.com\"]"
        );
        let hint = legacy_refusal_hint("protocol", mac).expect("mac text");
        assert!(hint.contains("turn on: SHA-1 MACs"), "{hint}");
    }

    /// SSH-015: the engine appends the list of legacy algorithms it still keeps off after russh's `theirs` list;
    /// the parser must keep reading the peer's names and ignore that trailing detail.
    #[test]
    fn trailing_engine_detail_does_not_hide_the_switches() {
        let message = concat!(
            "old: ssh protocol: No common Kex algorithm - ours: [\"curve25519-sha256\"], ",
            "theirs: [\"diffie-hellman-group14-sha1\", \"diffie-hellman-group1-sha1\"]; ",
            "legacy algorithms stay off for this host until you allow them: diffie-hellman-group1-sha1, ",
            "diffie-hellman-group14-sha1, SHA-1 ssh-rsa host key, CBC ciphers aes128-cbc, aes192-cbc, ",
            "aes256-cbc, 3des-cbc, SHA-1 MACs hmac-sha1, hmac-sha1-etm@openssh.com, SHA-1 ssh-rsa user signatures"
        );
        let hint = legacy_refusal_hint("protocol", message).expect("guided text");
        assert!(
            hint.contains("turn on: diffie-hellman-group14-sha1, diffie-hellman-group1-sha1"),
            "{hint}"
        );
    }

    #[test]
    fn other_failures_get_no_guided_text() {
        let message = concat!(
            "db1: ssh protocol: No common Kex algorithm - ours: [\"curve25519-sha256\"], ",
            "theirs: [\"diffie-hellman-group14-sha1\"]"
        );
        assert!(legacy_refusal_hint("network", message).is_none());
        let dsa = concat!(
            "old: ssh protocol: No common Key algorithm - ours: [\"ssh-ed25519\"], ",
            "theirs: [\"ssh-dss\"]"
        );
        assert!(
            legacy_refusal_hint("protocol", dsa).is_none(),
            "no switch enables DSA"
        );
        assert!(legacy_refusal_hint("protocol", "connection refused").is_none());
    }
}
