//! SESS-116: custom fields per session and per folder.
//!
//! Custom fields are typed key/value pairs stored in the session TOML (`fields = { site = "DC-East", rack = "B7" }`)
//! and in a folder record (`FolderRecord::fields`). A session inherits the fields of its folder and every ancestor
//! folder (the nearest folder wins), and its own fields win over all of them. Fields are plain text and never hold
//! secrets: a secret-looking key (password, token, secret, key, credential) is refused, values are single-line and
//! bounded. Fields are searchable (they are part of [`crate::Entry::search_text`]) and usable as `${field:KEY}`
//! variables ([`crate::variables`]).

use std::collections::BTreeMap;

/// Most custom fields on one session or folder.
pub const MAX_FIELDS: usize = 16;
/// Longest field key, in characters.
pub const MAX_KEY_CHARS: usize = 32;
/// Longest field value, in characters.
pub const MAX_VALUE_CHARS: usize = 200;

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

/// A field key: 1–[`MAX_KEY_CHARS`] characters from `A–Z a–z 0–9 . _ -`, starting with a letter, not secret-looking
/// (a `_`/`-`/`.`-separated part is a password/token/secret/key/credential word).
pub fn valid_key(key: &str) -> bool {
    let k = key.trim();
    let b = k.as_bytes();
    if !(1..=MAX_KEY_CHARS).contains(&b.len()) || !b[0].is_ascii_alphabetic() {
        return false;
    }
    if !b
        .iter()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
    {
        return false;
    }
    let upper = k.to_ascii_uppercase();
    !upper.split(['_', '-', '.']).any(is_secret_token)
}

pub fn validate_key(key: &str) -> Result<(), String> {
    if valid_key(key) {
        return Ok(());
    }
    let upper = key.to_ascii_uppercase();
    let reason = if upper.split(['_', '-', '.']).any(is_secret_token) {
        "a secret-looking field can't be stored (never put passwords, tokens or keys in a session)"
    } else {
        "use 1–32 letters, digits or . _ -, starting with a letter"
    };
    Err(format!(
        "invalid field name `{}`: {reason}",
        key.escape_debug()
    ))
}

pub fn validate_value(key: &str, value: &str) -> Result<(), String> {
    if value.chars().count() > MAX_VALUE_CHARS {
        return Err(format!(
            "the value of field `{key}` is too long (at most {MAX_VALUE_CHARS} characters)"
        ));
    }
    if value.chars().any(char::is_control) {
        return Err(format!(
            "the value of field `{key}` must be one line of text without control characters"
        ));
    }
    Ok(())
}

/// Validates a whole field set: count, every key and every value.
pub fn validate_fields(fields: &BTreeMap<String, String>) -> Result<(), String> {
    if fields.len() > MAX_FIELDS {
        return Err(format!("at most {MAX_FIELDS} custom fields are allowed"));
    }
    for (k, v) in fields {
        validate_key(k)?;
        validate_value(k, v)?;
    }
    Ok(())
}

/// The fields a session has in effect: the fields of its explicit folders from the root down (a nearer folder wins)
/// and then the session's own fields (the session wins over every folder).
pub fn effective_fields(
    entry: &crate::Entry,
    folder_records: &[crate::FolderRecord],
) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut chain: Vec<&crate::FolderRecord> = folder_records
        .iter()
        .filter(|r| !r.path.is_empty() && entry.folder.starts_with(&r.path))
        .collect();
    chain.sort_by_key(|r| r.path.len());
    for record in chain {
        for (k, v) in &record.fields {
            out.insert(k.clone(), v.clone());
        }
    }
    for (k, v) in &entry.fields {
        out.insert(k.clone(), v.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    fn folder(path: &[&str], fields: &[(&str, &str)]) -> crate::FolderRecord {
        crate::FolderRecord {
            path: path.iter().map(|s| s.to_string()).collect(),
            highlight_rules: None,
            fields: map(fields),
        }
    }

    #[test]
    fn valid_keys_pass_and_bad_or_secret_keys_fail() {
        for ok in ["site", "asset_tag", "rack", "Vendor-1", "a.b"] {
            assert!(valid_key(ok), "{ok}");
            assert!(validate_key(ok).is_ok());
        }
        for bad in [
            "",
            "1rack",
            "has space",
            "has/slash",
            "è",
            &"a".repeat(MAX_KEY_CHARS + 1),
        ] {
            assert!(!valid_key(bad), "{bad:?}");
        }
        for secret in [
            "password",
            "db_password",
            "api-token",
            "private.key",
            "secret",
            "credential",
        ] {
            assert!(!valid_key(secret), "{secret}");
            let err = validate_key(secret).unwrap_err();
            assert!(err.contains("secret-looking"), "{err}");
        }
    }

    #[test]
    fn values_must_be_one_line_and_bounded_and_sets_are_capped() {
        assert!(validate_value("site", "DC-East").is_ok());
        assert!(validate_value("site", "line1\nline2").is_err());
        assert!(validate_value("site", "tab\there").is_err());
        assert!(validate_value("site", &"x".repeat(MAX_VALUE_CHARS)).is_ok());
        assert!(validate_value("site", &"x".repeat(MAX_VALUE_CHARS + 1)).is_err());
        let mut many = BTreeMap::new();
        for i in 0..=MAX_FIELDS {
            many.insert(format!("field{i}"), "v".to_string());
        }
        assert!(validate_fields(&many).is_err());
        many.remove(&format!("field{MAX_FIELDS}"));
        assert!(validate_fields(&many).is_ok());
        assert!(validate_fields(&map(&[("site", "ok"), ("api_token", "x")])).is_err());
    }

    #[test]
    fn folders_inherit_root_to_leaf_and_the_session_wins() {
        let folders = vec![
            folder(
                &["DC-East"],
                &[("site", "DC-East"), ("region", "EU"), ("rack", "A1")],
            ),
            folder(
                &["DC-East", "Firewalls"],
                &[("rack", "B7"), ("vendor", "ACME")],
            ),
            folder(&["DC-West"], &[("site", "DC-West")]),
        ];
        let mut e = crate::entry("fw-1", "192.0.2.10", Some("ops"), None);
        e.folder = vec!["DC-East".into(), "Firewalls".into()];
        e.fields = map(&[("asset_tag", "F-42"), ("rack", "C3")]);
        let out = effective_fields(&e, &folders);
        assert_eq!(out.get("site").map(String::as_str), Some("DC-East"));
        assert_eq!(out.get("region").map(String::as_str), Some("EU"));
        assert_eq!(out.get("vendor").map(String::as_str), Some("ACME"));
        // The nearer folder beats the ancestor, the session beats both.
        assert_eq!(out.get("rack").map(String::as_str), Some("C3"));
        assert_eq!(out.get("asset_tag").map(String::as_str), Some("F-42"));
        assert!(!out.contains_key("unrelated"));
        // A session in another folder does not inherit DC-East fields.
        let mut other = crate::entry("web-1", "192.0.2.11", Some("ops"), None);
        other.folder = vec!["DC-West".into()];
        let out = effective_fields(&other, &folders);
        assert_eq!(out.len(), 1);
        assert_eq!(out.get("site").map(String::as_str), Some("DC-West"));
        // A sibling with a shared prefix only inherits the real ancestor.
        let mut sibling = crate::entry("x", "192.0.2.12", Some("ops"), None);
        sibling.folder = vec!["DC-East".into(), "Firewalls".into(), "Inner".into()];
        let out = effective_fields(&sibling, &folders);
        assert_eq!(out.get("vendor").map(String::as_str), Some("ACME"));
    }

    #[test]
    fn fields_are_optional_in_the_session_toml_and_round_trip() {
        let plain = crate::entry("web-1", "192.0.2.10", Some("ops"), None);
        let text = toml::to_string(&plain).expect("serialize");
        assert!(!text.contains("fields"), "{text}");
        let back: crate::Entry = toml::from_str(&text).expect("parse");
        assert!(back.fields.is_empty());
        let mut e = plain.clone();
        e.fields = map(&[("site", "DC-East"), ("rack", "B7")]);
        let text = toml::to_string(&e).expect("serialize");
        assert!(text.contains("fields"), "{text}");
        let back: crate::Entry = toml::from_str(&text).expect("parse");
        assert_eq!(back.fields, e.fields);
        let rec = folder(&["DC"], &[("site", "DC")]);
        let text = toml::to_string(&rec).expect("serialize");
        let back: crate::FolderRecord = toml::from_str(&text).expect("parse");
        assert_eq!(back.fields, rec.fields);
        // Unknown fields are still refused by Entry and FolderRecord.
        let mut with_unknown = toml::to_string(&e).expect("serialize");
        with_unknown.push_str("nope = 1\n");
        assert!(toml::from_str::<crate::Entry>(&with_unknown).is_err());
    }

    #[test]
    fn store_entry_with_fields_merges_inherited_fields_without_changing_the_store() {
        let dir = std::env::temp_dir().join(format!("myterm-fields-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let mut store = crate::Store::load(dir.join("sessions.toml")).expect("load");
        store
            .folder_records
            .push(folder(&["DC"], &[("site", "DC-East"), ("rack", "A1")]));
        let mut e = crate::entry("web-1", "192.0.2.10", Some("ops"), None);
        e.id = "s1".into();
        e.folder = vec!["DC".into()];
        e.fields = map(&[("rack", "B7")]);
        let id = store.add(e.clone()).expect("add");
        let merged = store.entry_with_fields(&e);
        assert_eq!(
            merged.fields.get("site").map(String::as_str),
            Some("DC-East")
        );
        assert_eq!(merged.fields.get("rack").map(String::as_str), Some("B7"));
        // The stored entry keeps only its own fields.
        let saved = store.get(&id).expect("saved");
        assert_eq!(saved.fields.len(), 1);
        assert_eq!(saved.fields.get("rack").map(String::as_str), Some("B7"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn own_fields_are_searchable_through_search_text() {
        let mut e = crate::entry("web-1", "192.0.2.10", Some("ops"), None);
        e.fields = map(&[("site", "DC-East"), ("asset_tag", "F-42")]);
        assert!(e.matches("F-42"));
        assert!(e.matches("dc-east"));
        assert!(e.matches("asset_tag"));
        assert!(!e.matches("unrelated"));
    }
}
