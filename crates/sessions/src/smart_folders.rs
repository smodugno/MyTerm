//! SESS-113: saved searches ("smart folders") over saved sessions.
//!
//! A saved search is a named filter with any combination of: tags (matched against a session's custom field keys and
//! values, its environment and its folder names), environment, kind, free text (see [`crate::Entry::matches`]) and
//! connection health. All given filters must match (AND). The definitions live in the local profile
//! (`saved-searches.toml`), never in the shared session files; names are unique, short and bounded (at most 32
//! searches). The matching is pure so the sidebar and the command box use the same rules.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::{Entry, Kind};

/// Most saved searches in the file.
pub const MAX_SEARCHES: usize = 32;
/// Longest name, in characters.
pub const MAX_NAME_CHARS: usize = 48;
/// Longest free-text query, in characters.
pub const MAX_TEXT_CHARS: usize = 200;
/// Most tags in one search.
pub const MAX_TAGS: usize = 8;

/// What the health filter asks of a session's last connection result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthFilter {
    /// Never connected / no result yet.
    Never,
    /// Last result was ok.
    Ok,
    /// Last result was a failure (auth, host-key stop, unreachable).
    Failing,
}

/// The health state of one session, given to [`SavedSearch::matches`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HealthState {
    #[default]
    Never,
    Ok,
    Failing,
}

/// One saved search.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct SavedSearch {
    pub name: String,
    /// Any of these words must match a custom field key/value, the environment or a folder name (case-insensitive).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Exact environment tag (case-insensitive, trimmed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
    /// Session kind (ssh, local, serial, telnet, rdp, vnc, mosh).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<Kind>,
    /// Free text, same rules as the sidebar filter ([`Entry::matches`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Connection health filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health: Option<HealthFilter>,
}

impl SavedSearch {
    /// Validates the name and every filter field. An empty filter (no criteria) is refused so a "smart folder" can't
    /// silently mean every session.
    pub fn validate(&self) -> Result<(), String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("a saved search needs a name".into());
        }
        if name.chars().count() > MAX_NAME_CHARS {
            return Err(format!(
                "the saved search name is too long (at most {MAX_NAME_CHARS} characters)"
            ));
        }
        if name.chars().any(char::is_control) {
            return Err("the saved search name must be one line of text".into());
        }
        if self.tags.len() > MAX_TAGS {
            return Err(format!("at most {MAX_TAGS} tags are allowed"));
        }
        for t in &self.tags {
            let t = t.trim();
            if t.is_empty() || t.chars().count() > 60 || t.chars().any(char::is_control) {
                return Err(format!(
                    "invalid tag `{}`: use up to 60 characters without control characters",
                    t.escape_debug()
                ));
            }
        }
        if let Some(e) = &self.environment
            && (e.trim().is_empty() || e.chars().count() > 60 || e.chars().any(char::is_control))
        {
            return Err("invalid environment filter".into());
        }
        if let Some(t) = &self.text
            && (t.chars().count() > MAX_TEXT_CHARS || t.chars().any(char::is_control))
        {
            return Err(format!(
                "the text filter is too long (at most {MAX_TEXT_CHARS} characters) or has control characters"
            ));
        }
        if self.tags.is_empty()
            && self.environment.is_none()
            && self.kind.is_none()
            && self.text.is_none()
            && self.health.is_none()
        {
            return Err(
                "a saved search needs at least one filter (tag, environment, kind, text or health)"
                    .into(),
            );
        }
        Ok(())
    }

    /// Whether `entry` matches every filter of this search. `health` is the session's last known result.
    pub fn matches(&self, entry: &Entry, health: HealthState) -> bool {
        if let Some(k) = self.kind
            && entry.kind != k
        {
            return false;
        }
        if let Some(env) = &self.environment {
            let want = env.trim().to_lowercase();
            let got = entry
                .environment
                .as_deref()
                .map(str::trim)
                .unwrap_or("")
                .to_lowercase();
            if got != want {
                return false;
            }
        }
        if let Some(text) = &self.text
            && !entry.matches(text)
        {
            return false;
        }
        if let Some(h) = self.health {
            let ok = match h {
                HealthFilter::Never => health == HealthState::Never,
                HealthFilter::Ok => health == HealthState::Ok,
                HealthFilter::Failing => health == HealthState::Failing,
            };
            if !ok {
                return false;
            }
        }
        if !self.tags.is_empty() {
            // Tags match if ANY tag matches (a session tagged site=DC is found by "dc"); combine several tags with
            // the same word list: every tag must match something (AND between tags).
            for tag in &self.tags {
                let t = tag.trim().to_lowercase();
                let mut hay = Vec::new();
                hay.push(entry.environment.clone().unwrap_or_default().to_lowercase());
                hay.push(entry.folder.join("/").to_lowercase());
                for (k, v) in &entry.fields {
                    hay.push(k.to_lowercase());
                    hay.push(v.to_lowercase());
                }
                if !hay.iter().any(|h| h.contains(&t)) {
                    return false;
                }
            }
        }
        true
    }

    /// Short summary for the sidebar/box: "env=prod, kind=ssh, text=db, health=ok, tags=dc".
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if let Some(e) = &self.environment {
            parts.push(format!("env={e}"));
        }
        if let Some(k) = self.kind {
            parts.push(format!("kind={}", k.name()));
        }
        if let Some(t) = &self.text {
            parts.push(format!("text={t}"));
        }
        if let Some(h) = self.health {
            parts.push(format!(
                "health={}",
                match h {
                    HealthFilter::Never => "never",
                    HealthFilter::Ok => "ok",
                    HealthFilter::Failing => "failing",
                }
            ));
        }
        if !self.tags.is_empty() {
            parts.push(format!("tags={}", self.tags.join(" ")));
        }
        parts.join(", ")
    }
}

fn key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// All saved searches (the contents of `saved-searches.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct SavedSearches {
    #[serde(default, rename = "search", skip_serializing_if = "Vec::is_empty")]
    pub searches: Vec<SavedSearch>,
}

impl SavedSearches {
    pub fn get(&self, name: &str) -> Option<&SavedSearch> {
        let k = key(name);
        self.searches.iter().find(|s| key(&s.name) == k)
    }

    /// Adds a search after validation; the name must be unique (case-insensitive).
    pub fn add(&mut self, search: SavedSearch) -> Result<(), String> {
        search.validate()?;
        if self.searches.len() >= MAX_SEARCHES {
            return Err(format!("at most {MAX_SEARCHES} saved searches are allowed"));
        }
        if self.get(&search.name).is_some() {
            return Err(format!(
                "a saved search named \"{}\" already exists",
                search.name.trim()
            ));
        }
        let mut s = search;
        s.name = s.name.trim().to_string();
        s.tags = s
            .tags
            .into_iter()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();
        self.searches.push(s);
        Ok(())
    }

    /// Removes the search with this name; returns whether one was removed.
    pub fn remove(&mut self, name: &str) -> bool {
        let k = key(name);
        let before = self.searches.len();
        self.searches.retain(|s| key(&s.name) != k);
        self.searches.len() != before
    }

    /// The entries that match the named search, in their input order. `None` when the search does not exist.
    pub fn filter<'a>(
        &self,
        name: &str,
        entries: &'a [Entry],
        health: &dyn Fn(&Entry) -> HealthState,
    ) -> Option<Vec<&'a Entry>> {
        let search = self.get(name)?;
        Some(
            entries
                .iter()
                .filter(|e| search.matches(e, health(e)))
                .collect(),
        )
    }
}

/// Where the local saved searches live (`saved-searches.toml` in the data folder).
pub fn path() -> Option<PathBuf> {
    crate::data_dir().map(|d| d.join("saved-searches.toml"))
}

pub fn load_from(path: &Path) -> Result<SavedSearches, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(SavedSearches::default()),
        Err(e) => return Err(e.to_string()),
    };
    let set: SavedSearches = toml::from_str(&text).map_err(|e| e.to_string())?;
    if set.searches.len() > MAX_SEARCHES {
        return Err(format!("at most {MAX_SEARCHES} saved searches are allowed"));
    }
    for s in &set.searches {
        s.validate()?;
    }
    let mut seen = std::collections::HashSet::new();
    for s in &set.searches {
        if !seen.insert(key(&s.name)) {
            return Err(format!("duplicate saved search name \"{}\"", s.name));
        }
    }
    Ok(set)
}

pub fn save_to(set: &SavedSearches, path: &Path) -> Result<(), String> {
    if set.searches.len() > MAX_SEARCHES {
        return Err(format!("at most {MAX_SEARCHES} saved searches are allowed"));
    }
    for s in &set.searches {
        s.validate()?;
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = toml::to_string_pretty(set).map_err(|e| e.to_string())?;
    myterm_paths::store::write_atomic(path, text.as_bytes(), true).map_err(|e| e.to_string())
}

pub fn load() -> SavedSearches {
    match path() {
        Some(p) => load_from(&p).unwrap_or_default(),
        None => SavedSearches::default(),
    }
}

pub fn save(set: &SavedSearches) -> Result<(), String> {
    match path() {
        Some(p) => save_to(set, &p),
        None => Err("No data folder to save saved searches into.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, env: Option<&str>, kind: Kind) -> Entry {
        let mut e = crate::entry(name, "192.0.2.10", Some("ops"), None);
        e.kind = kind;
        e.environment = env.map(str::to_string);
        e.folder = vec!["DC-East".into()];
        e
    }

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "myterm-smart-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir.join("saved-searches.toml")
    }

    #[test]
    fn validation_refuses_empty_names_empty_filters_and_bad_values() {
        let ok = SavedSearch {
            name: "Prod web".into(),
            environment: Some("prod".into()),
            ..Default::default()
        };
        assert!(ok.validate().is_ok());
        assert!(SavedSearch::default().validate().is_err());
        let empty = SavedSearch {
            name: "all".into(),
            ..Default::default()
        };
        assert!(empty.validate().is_err());
        let long_name = SavedSearch {
            name: "x".repeat(MAX_NAME_CHARS + 1),
            kind: Some(Kind::Ssh),
            ..Default::default()
        };
        assert!(long_name.validate().is_err());
        let bad_tag = SavedSearch {
            name: "t".into(),
            tags: vec!["ok".into(), "two words are fine".into()],
            ..Default::default()
        };
        assert!(bad_tag.validate().is_ok());
        let ctrl = SavedSearch {
            name: "bad".into(),
            text: Some("a\nb".into()),
            ..Default::default()
        };
        assert!(ctrl.validate().is_err());
        let too_many_tags = SavedSearch {
            name: "tags".into(),
            tags: (0..=MAX_TAGS).map(|i| format!("t{i}")).collect(),
            ..Default::default()
        };
        assert!(too_many_tags.validate().is_err());
        let long_text = SavedSearch {
            name: "long".into(),
            text: Some("x".repeat(MAX_TEXT_CHARS + 1)),
            ..Default::default()
        };
        assert!(long_text.validate().is_err());
    }

    #[test]
    fn filters_combine_with_and_and_match_environment_kind_text_health() {
        let mut e = entry("web-1", Some("prod"), Kind::Ssh);
        e.fields.insert("site".into(), "DC-East".into());
        let s = SavedSearch {
            name: "prod ssh".into(),
            environment: Some("PROD ".into()),
            kind: Some(Kind::Ssh),
            text: Some("web".into()),
            ..Default::default()
        };
        assert!(s.matches(&e, HealthState::Ok));
        // Environment mismatch, kind mismatch, text mismatch.
        let mut other = e.clone();
        other.environment = Some("lab".into());
        assert!(!s.matches(&other, HealthState::Ok));
        other = e.clone();
        other.kind = Kind::Local;
        assert!(!s.matches(&other, HealthState::Ok));
        other = e.clone();
        other.name = "db-2".into();
        assert!(!s.matches(&other, HealthState::Ok));
        // Health filters.
        for (filter, ok_state, expected) in [
            (HealthFilter::Never, HealthState::Never, true),
            (HealthFilter::Never, HealthState::Ok, false),
            (HealthFilter::Ok, HealthState::Ok, true),
            (HealthFilter::Ok, HealthState::Failing, false),
            (HealthFilter::Failing, HealthState::Failing, true),
            (HealthFilter::Failing, HealthState::Never, false),
        ] {
            let h = SavedSearch {
                name: "h".into(),
                health: Some(filter),
                ..Default::default()
            };
            assert_eq!(h.matches(&e, ok_state), expected, "{filter:?}/{ok_state:?}");
        }
    }

    #[test]
    fn tags_match_field_keys_values_environment_and_folders() {
        let mut e = entry("web-1", Some("prod"), Kind::Ssh);
        e.fields.insert("asset_tag".into(), "F-42".into());
        e.fields.insert("vendor".into(), "ACME".into());
        for (tag, ok) in [
            ("acme", true),
            ("F-42", true),
            ("asset_tag", true),
            ("prod", true),
            ("dc-east", true),
            ("nope", false),
        ] {
            let s = SavedSearch {
                name: "t".into(),
                tags: vec![tag.into()],
                ..Default::default()
            };
            assert_eq!(s.matches(&e, HealthState::Never), ok, "{tag}");
        }
        // Two tags: both must match.
        let both = SavedSearch {
            name: "both".into(),
            tags: vec!["acme".into(), "prod".into()],
            ..Default::default()
        };
        assert!(both.matches(&e, HealthState::Never));
        let one_missing = SavedSearch {
            name: "one".into(),
            tags: vec!["acme".into(), "west".into()],
            ..Default::default()
        };
        assert!(!one_missing.matches(&e, HealthState::Never));
        assert_eq!(both.summary(), "tags=acme prod");
    }

    #[test]
    fn set_add_remove_get_and_filter() {
        let mut set = SavedSearches::default();
        let a = SavedSearch {
            name: "Prod".into(),
            environment: Some("prod".into()),
            ..Default::default()
        };
        set.add(a).expect("add");
        assert!(
            set.add(SavedSearch {
                name: " prod ".into(),
                kind: Some(Kind::Ssh),
                ..Default::default()
            })
            .is_err(),
            "names are unique ignoring case and spaces"
        );
        assert!(
            set.add(SavedSearch {
                name: "prod".into(),
                ..Default::default()
            })
            .is_err(),
            "an empty filter is refused"
        );
        set.add(SavedSearch {
            name: "lab ssh".into(),
            environment: Some("lab".into()),
            kind: Some(Kind::Ssh),
            ..Default::default()
        })
        .expect("add lab");
        let entries = vec![
            entry("a", Some("prod"), Kind::Ssh),
            entry("b", Some("lab"), Kind::Ssh),
            entry("c", Some("lab"), Kind::Local),
        ];
        let health = |_: &Entry| HealthState::Never;
        let prod: Vec<&str> = set
            .filter("prod", &entries, &health)
            .expect("found")
            .into_iter()
            .map(|e| e.name.as_str())
            .collect();
        assert_eq!(prod, vec!["a"]);
        let lab: Vec<&str> = set
            .filter("LAB SSH", &entries, &health)
            .expect("found")
            .into_iter()
            .map(|e| e.name.as_str())
            .collect();
        assert_eq!(lab, vec!["b"]);
        assert!(set.filter("missing", &entries, &health).is_none());
        assert!(set.remove("prod"));
        assert!(!set.remove("prod"));
        assert!(set.get("lab ssh").is_some());
    }

    #[test]
    fn file_round_trip_and_invalid_files_are_refused() {
        let path = tmp("roundtrip");
        let mut set = SavedSearches::default();
        set.add(SavedSearch {
            name: "Prod web".into(),
            tags: vec!["dc".into()],
            environment: Some("prod".into()),
            kind: Some(Kind::Ssh),
            text: Some("web".into()),
            health: Some(HealthFilter::Ok),
        })
        .expect("add");
        save_to(&set, &path).expect("save");
        let back = load_from(&path).expect("load");
        assert_eq!(back, set);
        assert!(
            load_from(&tmp("missing"))
                .expect("missing is empty")
                .searches
                .is_empty()
        );
        // Empty filter in the file is refused, duplicate names are refused.
        std::fs::write(&path, "[[search]]\nname = \"x\"\n").expect("write");
        assert!(load_from(&path).is_err());
        std::fs::write(
            &path,
            "[[search]]\nname = \"x\"\nkind = \"ssh\"\n[[search]]\nname = \"X\"\nkind = \"local\"\n",
        )
        .expect("write");
        assert!(load_from(&path).is_err());
        // Unknown field is refused.
        std::fs::write(
            &path,
            "[[search]]\nname = \"x\"\nkind = \"ssh\"\nbogus = 1\n",
        )
        .expect("write");
        assert!(load_from(&path).is_err());
        // Too many searches are refused.
        let mut many = SavedSearches::default();
        for i in 0..MAX_SEARCHES {
            many.add(SavedSearch {
                name: format!("s{i}"),
                kind: Some(Kind::Ssh),
                ..Default::default()
            })
            .expect("add");
        }
        assert!(
            many.add(SavedSearch {
                name: "extra".into(),
                kind: Some(Kind::Ssh),
                ..Default::default()
            })
            .is_err()
        );
    }
}
