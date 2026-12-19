//! The machine-wide update policy (UPDATE_SYSTEM.md "Policy"). Admin-owned, optional, and **fail closed**:
//!
//! - no policy → [`Loaded::None`] (the user decides);
//! - a policy that exists but can't be read, is oversized, isn't valid TOML or has an unknown key or value in
//!   `[updates]` → [`Loaded::Damaged`]: updates are unavailable (no network at all), never "no policy";
//! - a policy that anybody but the administrator could have written → [`Loaded::Untrusted`]: ignored, with a
//!   visible notice. On macOS and Linux the file and its folder must be owned by root and not group- or
//!   world-writable. On Windows `%ProgramData%` lets standard users create folders, so the file there is never
//!   trusted; Windows policy comes from `HKLM\SOFTWARE\Policies\MyTerm\Updates` (admin-only by default, and what
//!   Group Policy writes).

use crate::source::Policy;
use std::path::{Path, PathBuf};

/// Largest policy file read.
pub const POLICY_MAX: u64 = 64 * 1024;

/// What the policy lookup found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loaded {
    None,
    Ok(Policy),
    /// Updates are unavailable until the administrator fixes it.
    Damaged(String),
    /// Ignored (the user's own settings apply); shown on the Updates page.
    Untrusted(String),
}

impl Loaded {
    /// The policy in force (none for damaged/untrusted: a damaged one also makes updates unavailable).
    pub fn policy(&self) -> Policy {
        match self {
            Loaded::Ok(p) => p.clone(),
            _ => Policy::default(),
        }
    }
}

/// Parses the `[updates]` table of a policy file (other tables are for other parts of the app).
pub fn parse(text: &str) -> Result<Policy, String> {
    #[derive(serde::Deserialize, Default)]
    struct File {
        #[serde(default)]
        updates: Option<Policy>,
    }
    let f: File = toml::from_str(text).map_err(|e| e.message().to_string())?;
    let p = f.updates.unwrap_or_default();
    if let Some(c) = &p.checks
        && !matches!(c.as_str(), "off" | "manual" | "on")
    {
        return Err(format!(
            "checks = {c:?} (use \"off\", \"manual\" or \"on\")"
        ));
    }
    Ok(p)
}

/// The policy file location for this OS (`None` on Windows: see the module docs).
pub fn file_path() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        Some("/Library/Application Support/MyTerm/policy.toml".into())
    } else if cfg!(windows) {
        None
    } else {
        Some("/etc/MyTerm/policy.toml".into())
    }
}

/// Owner and permission rule for a policy file and its folder (Unix): owned by root, not group/world writable, a
/// regular file (not a link).
#[cfg(unix)]
pub fn unix_trusted(
    file: &std::fs::Metadata,
    dir: &std::fs::Metadata,
    owner: u32,
) -> Result<(), String> {
    use std::os::unix::fs::MetadataExt;
    if !file.file_type().is_file() {
        return Err("the policy file is not a regular file".into());
    }
    for (what, m) in [("file", file), ("folder", dir)] {
        if m.uid() != owner {
            return Err(format!("the policy {what} is not owned by root"));
        }
        if m.mode() & 0o022 != 0 {
            return Err(format!("the policy {what} is writable by other users"));
        }
    }
    Ok(())
}

/// Reads and checks a policy file (Unix rule; `owner` is root's uid outside tests).
#[cfg(unix)]
pub fn load_file(path: &Path, owner: u32) -> Loaded {
    let file = match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Loaded::None,
        Err(e) => return Loaded::Damaged(format!("{}: {e}", path.display())),
        Ok(m) => m,
    };
    let dir = match path.parent().map(std::fs::symlink_metadata) {
        Some(Ok(m)) => m,
        _ => return Loaded::Damaged(format!("{}: its folder can't be read", path.display())),
    };
    if let Err(why) = unix_trusted(&file, &dir, owner) {
        return Loaded::Untrusted(format!("{} is ignored: {why}", path.display()));
    }
    read_checked(path, file.len())
}

#[cfg_attr(not(unix), allow(dead_code))]
fn read_checked(path: &Path, len: u64) -> Loaded {
    if len > POLICY_MAX {
        return Loaded::Damaged(format!("{} is larger than 64 KB", path.display()));
    }
    match std::fs::read_to_string(path) {
        Err(e) => Loaded::Damaged(format!("{}: {e}", path.display())),
        Ok(text) => match parse(&text) {
            Ok(p) => Loaded::Ok(p),
            Err(e) => Loaded::Damaged(format!("{}: {e}", path.display())),
        },
    }
}

/// The policy on this machine.
pub fn load() -> Loaded {
    #[cfg(unix)]
    {
        match file_path() {
            Some(p) => load_file(&p, 0),
            None => Loaded::None,
        }
    }
    #[cfg(windows)]
    {
        windows_policy()
    }
    #[cfg(not(any(unix, windows)))]
    {
        Loaded::None
    }
}

#[cfg(windows)]
fn windows_policy() -> Loaded {
    let planted = std::env::var_os("ProgramData")
        .map(|p| PathBuf::from(p).join("MyTerm").join("policy.toml"))
        .filter(|p| p.exists());
    let Ok(key) = windows_registry::LOCAL_MACHINE.open(r"SOFTWARE\Policies\MyTerm\Updates") else {
        return match planted {
            Some(p) => Loaded::Untrusted(format!(
                "{} is ignored: on Windows the update policy is read from HKLM\\SOFTWARE\\Policies\\MyTerm\\Updates",
                p.display()
            )),
            None => Loaded::None,
        };
    };
    let text = |name: &str| key.get_string(name).ok().filter(|s| !s.trim().is_empty());
    let mirrors = key
        .get_multi_string("Mirrors")
        .ok()
        .or_else(|| text("Mirrors").map(|s| s.split(';').map(str::to_string).collect()))
        .unwrap_or_default()
        .into_iter()
        .map(|m| m.trim().to_string())
        .filter(|m| !m.is_empty())
        .collect();
    let p = Policy {
        mirrors,
        checks: text("Checks"),
        allow_previews: key.get_u32("AllowPreviews").ok().map(|v| v != 0),
        contact: text("Contact"),
    };
    match &p.checks {
        Some(c) if !matches!(c.as_str(), "off" | "manual" | "on") => Loaded::Damaged(format!(
            "HKLM\\SOFTWARE\\Policies\\MyTerm\\Updates: Checks = {c:?} (use off, manual or on)"
        )),
        _ => Loaded::Ok(p),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_updates_table_parses_and_other_tables_are_ignored() {
        let p = parse(
            "[updates]\nmirrors = [\"https://mirror.corp.test/MyTerm/\"]\nchecks = \"manual\"\nallow_previews = false\ncontact = \"it@corp\"\n[other]\nx = 1\n",
        )
        .expect("ok");
        assert_eq!(p.mirrors, ["https://mirror.corp.test/MyTerm/"]);
        assert_eq!(p.checks.as_deref(), Some("manual"));
        assert_eq!(p.allow_previews, Some(false));
        assert_eq!(parse("").expect("empty"), Policy::default());
        assert_eq!(
            parse("[other]\ny = 2\n").expect("no table"),
            Policy::default()
        );
    }

    /// M3: one typo must not lift the restriction: damaged, not "no policy".
    #[test]
    fn a_broken_policy_is_an_error_not_an_empty_policy() {
        for bad in [
            "not toml [",
            "[updates]\nmirror = [\"https://m.test/\"]\n",
            "[updates]\nchecks = \"of\"\n",
            "[updates]\nmirrors = \"https://m.test/\"\n",
        ] {
            assert!(parse(bad).is_err(), "{bad:?}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn files_others_can_write_are_ignored_and_damaged_ones_fail_closed() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let dir = tempfile::tempdir().expect("d");
        let me = std::fs::metadata(dir.path()).expect("m").uid();
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o755))
            .expect("chmod");
        let f = dir.path().join("policy.toml");
        assert_eq!(load_file(&f, me), Loaded::None);
        std::fs::write(&f, "[updates]\nchecks = \"off\"\n").expect("w");
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o644)).expect("chmod");
        assert!(
            matches!(load_file(&f, me), Loaded::Ok(ref p) if p.checks.as_deref() == Some("off"))
        );
        // Not owned by the required owner (root, in the app).
        assert!(matches!(load_file(&f, me + 1), Loaded::Untrusted(_)));
        // Group/world writable file or folder.
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o666)).expect("chmod");
        assert!(matches!(load_file(&f, me), Loaded::Untrusted(_)));
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o644)).expect("chmod");
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o777))
            .expect("chmod");
        assert!(matches!(load_file(&f, me), Loaded::Untrusted(_)));
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o755))
            .expect("chmod");
        // A link is not a policy file.
        let link = dir.path().join("link.toml");
        std::os::unix::fs::symlink(&f, &link).expect("ln");
        assert!(matches!(load_file(&link, me), Loaded::Untrusted(_)));
        // Trusted owner, but broken or oversized: damaged.
        std::fs::write(&f, "[updates]\nchecks = \"of\"\n").expect("w");
        assert!(matches!(load_file(&f, me), Loaded::Damaged(_)));
        std::fs::write(&f, vec![b'#'; 70 * 1024]).expect("w");
        assert!(matches!(load_file(&f, me), Loaded::Damaged(_)));
    }
}
