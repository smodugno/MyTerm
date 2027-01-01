//! CycloneDX SBOM generation and validation (REL-001).
//!
//! `cargo xtask sbom <outfile>`: writes a CycloneDX 1.5 JSON SBOM for the workspace. It covers every crate in
//! `Cargo.lock` (the full dependency tree, including the vendored `third_party/russh` copy) plus the bundled
//! binaries (ConPTY/OpenConsole on Windows, the bundled fonts) and the root application, and it validates the
//! result before writing. `cargo xtask sbom --check` regenerates in memory and fails if the on-disk SBOM differs,
//! so CI can prove the attached SBOM matches the locked dependency set.
//!
//! Reproducible: with `SOURCE_DATE_EPOCH` set the timestamp and the BOM serial number are derived from it and
//! the sorted component list, so two builds of the same lockfile produce byte-identical SBOMs; without it the
//! time is "now".

use serde_json::{Value, json};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// CycloneDX spec version this tool emits (1.5 is the last fully released spec and is what `cyclonedx-cli`
/// and `gh attestation` tooling read).
const SPEC_VERSION: &str = "1.5";
const BOM_FORMAT: &str = "CycloneDX";
const TOOL_NAME: &str = "myterm-xtask-sbom";

/// The bundled binaries and fonts every platform ships beside the app. They are not Cargo crates, so they are
/// added here; the release attaches them next to the packages.
const BUNDLED_BINARIES: &[(&str, &str, &str)] = &[
    (
        "ConPTY",
        "Microsoft Console Process Manager (Windows terminal backend, bundled with the app)",
        "pkg:generic/conpty@1.0",
    ),
    (
        "OpenConsole",
        "Open Console host used by the Windows PTY integration, bundled with the app",
        "pkg:generic/openconsole@1.0",
    ),
    (
        "fonts",
        "Bundled monospace fonts (Consolas/Cascadia fallback data) shipped inside the packages",
        "pkg:generic/myterm-fonts@1.0",
    ),
];

/// A parsed `Cargo.lock` package: name, version and whether it is a registry/git/path dependency.
struct LockPackage {
    name: String,
    version: String,
}

/// Reads `Cargo.lock` at `root` and returns its packages in file order.
fn lock_packages(root: &Path) -> Result<Vec<LockPackage>, String> {
    let lock = root.join("Cargo.lock");
    let text =
        std::fs::read_to_string(&lock).map_err(|e| format!("read {}: {e}", lock.display()))?;
    let parsed: toml::Value =
        toml::from_str(&text).map_err(|e| format!("parse Cargo.lock: {e}"))?;
    let mut out = Vec::new();
    if let Some(packages) = parsed.get("package").and_then(|p| p.as_array()) {
        for p in packages {
            let name = p
                .get("name")
                .and_then(|n| n.as_str())
                .ok_or_else(|| "Cargo.lock package without a name".to_string())?
                .to_string();
            let version = p
                .get("version")
                .and_then(|v| v.as_str())
                .ok_or_else(|| format!("Cargo.lock package {name} without a version"))?
                .to_string();
            out.push(LockPackage { name, version });
        }
    }
    if out.is_empty() {
        return Err("Cargo.lock lists no packages".into());
    }
    Ok(out)
}

fn timestamp() -> String {
    match std::env::var("SOURCE_DATE_EPOCH") {
        Ok(v) => match v.parse::<u64>() {
            Ok(secs) => {
                let _ = secs;
                // RFC 3339 from the epoch seconds.
                chrono_rfc3339(secs)
            }
            Err(_) => empty_timestamp(),
        },
        Err(_) => empty_timestamp(),
    }
}

/// RFC 3339 UTC from unix seconds (no chrono dependency).
fn chrono_rfc3339(secs: u64) -> String {
    // Days since epoch, then civil-from-days (Howard Hinnant's algorithm).
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32; // [1, 12]
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn empty_timestamp() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    chrono_rfc3339(now)
}

/// Deterministic UUID v4-shaped serial number from the sorted component keys and the timestamp, so the BOM is
/// stable for a fixed lockfile (no random crate needed).
/// Deterministic UUID v4-shaped serial number from the sorted component purls, so the BOM is stable for a fixed
/// lockfile (no random source, no timestamp in the seed: two builds of the same lockfile give the same BOM).
fn serial_number(components: &[Value]) -> String {
    let mut seed = String::new();
    let mut sorted: Vec<&str> = components
        .iter()
        .filter_map(|c| c.get("purl").and_then(|v| v.as_str()))
        .collect();
    sorted.sort();
    for s in &sorted {
        seed.push_str(s);
        seed.push('\u{1f}');
    }
    // FNV-1a 128 (two independent hashes), rendered as a 32-hex urn:uuid shape.
    let mut h1: u64 = 0xcbf29ce484222325;
    let mut h2: u64 = 0x9e3779b97f4a7c15;
    for b in seed.bytes() {
        h1 ^= b as u64;
        h1 = h1.wrapping_mul(0x100000001b3);
        h2 ^= b as u64;
        h2 = h2.wrapping_mul(0x100000001b3);
    }
    let hex = format!("{h1:016x}{h2:016x}");
    format!(
        "urn:uuid:{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

fn purl(name: &str, version: &str) -> String {
    // Cargo names are already URL-safe enough for a purl namespace.
    format!("pkg:cargo/{name}@{version}")
}

/// Builds the CycloneDX 1.5 JSON document for the workspace at `root`.
pub fn generate(root: &Path) -> Result<String, String> {
    let packages = lock_packages(root)?;
    let timestamp = timestamp();

    let mut components: Vec<Value> = Vec::new();
    for p in &packages {
        components.push(json!({
            "type": "library",
            "bom-ref": purl(&p.name, &p.version),
            "name": p.name,
            "version": p.version,
            "purl": purl(&p.name, &p.version),
        }));
    }
    for (name, desc, purl_ref) in BUNDLED_BINARIES {
        components.push(json!({
            "type": "file",
            "bom-ref": purl_ref,
            "name": name,
            "version": "1.0",
            "purl": purl_ref,
            "description": desc,
        }));
    }
    // Deterministic order: sort by purl so two builds with the same inputs give the same bytes.
    components.sort_by(|a, b| {
        let ka = a.get("purl").and_then(|v| v.as_str()).unwrap_or("");
        let kb = b.get("purl").and_then(|v| v.as_str()).unwrap_or("");
        ka.cmp(kb)
    });

    let root_component = json!({
        "type": "application",
        "bom-ref": "pkg:cargo/myterm-desktop@0.1.4",
        "name": "MyTerm",
        "version": "0.1.4",
        "purl": "pkg:cargo/myterm-desktop@0.1.4",
        "description": "Remote infrastructure workstation: terminals, SSH, SFTP and tunnels",
    });

    let doc = json!({
        "bomFormat": BOM_FORMAT,
        "specVersion": SPEC_VERSION,
        "serialNumber": serial_number(&components),
        "version": 1,
        "metadata": {
            "timestamp": timestamp,
            "tools": [{
                "vendor": "MyTerm",
                "name": TOOL_NAME,
                "version": env!("CARGO_PKG_VERSION"),
            }],
            "component": root_component,
        },
        "components": components,
    });

    serde_json::to_string_pretty(&doc).map_err(|e| format!("serialize SBOM: {e}"))
}

/// Structural validation of a CycloneDX JSON document: format, spec version, serial number, a metadata root
/// component of type application, and a non-empty components list where every component has a type and a purl
/// that starts with `pkg:`. Returns the first problem or `Ok(())`.
pub fn validate(sbom: &str) -> Result<(), String> {
    let doc: Value = serde_json::from_str(sbom).map_err(|e| format!("not JSON: {e}"))?;
    if doc.get("bomFormat").and_then(|v| v.as_str()) != Some(BOM_FORMAT) {
        return Err("bomFormat is not CycloneDX".into());
    }
    if doc.get("specVersion").and_then(|v| v.as_str()) != Some(SPEC_VERSION) {
        return Err(format!("specVersion is not {SPEC_VERSION}"));
    }
    let serial = doc
        .get("serialNumber")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "serialNumber missing".to_string())?;
    if !serial.starts_with("urn:uuid:") || serial.len() != 45 {
        return Err("serialNumber is not a urn:uuid".into());
    }
    let meta = doc
        .get("metadata")
        .and_then(|m| m.as_object())
        .ok_or_else(|| "metadata missing".to_string())?;
    let root = meta
        .get("component")
        .and_then(|c| c.as_object())
        .ok_or_else(|| "metadata.component missing".to_string())?;
    if root.get("type").and_then(|v| v.as_str()) != Some("application") {
        return Err("metadata.component.type is not application".into());
    }
    let components = doc
        .get("components")
        .and_then(|c| c.as_array())
        .ok_or_else(|| "components missing".to_string())?;
    if components.is_empty() {
        return Err("components is empty".into());
    }
    for c in components {
        let o = c
            .as_object()
            .ok_or_else(|| "component not an object".to_string())?;
        if o.get("type").and_then(|v| v.as_str()).is_none() {
            return Err("component without type".into());
        }
        let purl = o
            .get("purl")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "component without purl".to_string())?;
        if !purl.starts_with("pkg:") {
            return Err(format!("component purl is not a purl: {purl}"));
        }
        if o.get("name").and_then(|v| v.as_str()).is_none() {
            return Err(format!("component {purl} without name"));
        }
    }
    // Every purl must be unique (no duplicated crate entries).
    let mut seen = std::collections::HashSet::new();
    for c in components {
        let purl = c.get("purl").and_then(|v| v.as_str()).unwrap_or("");
        if !seen.insert(purl.to_string()) {
            return Err(format!("duplicate component purl: {purl}"));
        }
    }
    Ok(())
}

/// `cargo xtask sbom <outfile>` (or stdout) with `--check` comparing against an existing file.
pub fn run(root: &Path, out: Option<&Path>, check: bool) -> Result<String, String> {
    let sbom = generate(root)?;
    if check {
        match out {
            Some(path) => {
                let on_disk = std::fs::read_to_string(path)
                    .map_err(|e| format!("read {} for --check: {e}", path.display()))?;
                if on_disk.trim() != sbom.trim() {
                    return Err(format!(
                        "{} is stale: regenerate with `cargo xtask sbom {}`",
                        path.display(),
                        path.display()
                    ));
                }
            }
            None => return Err("--check needs --out <file>".into()),
        }
    }
    validate(&sbom)?;
    if let Some(path) = out {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        std::fs::write(path, format!("{sbom}\n"))
            .map_err(|e| format!("write {}: {e}", path.display()))?;
        Ok(format!(
            "wrote and validated CycloneDX SBOM: {}",
            path.display()
        ))
    } else {
        Ok(sbom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .to_path_buf()
    }

    #[test]
    fn generated_sbom_is_valid_and_covers_workspace_and_bundled_binaries() {
        let root = repo_root();
        let sbom = generate(&root).unwrap();
        validate(&sbom).unwrap();
        for want in [
            "myterm-desktop",
            "myterm-ssh",
            "myterm-files",
            "myterm-terminal",
        ] {
            assert!(
                sbom.contains(&format!("pkg:cargo/{want}@"))
                    || sbom.contains(&format!("\"name\": \"{want}\"")),
                "SBOM missing {want}"
            );
        }
        // Bundled binaries are present as file components.
        for name in ["ConPTY", "OpenConsole", "fonts"] {
            assert!(
                sbom.contains(&format!("\"name\": \"{name}\"")),
                "SBOM missing bundled {name}"
            );
        }
    }

    #[test]
    fn serial_number_is_deterministic_for_fixed_inputs() {
        let root = repo_root();
        let a = generate(&root).unwrap();
        // Re-running in the same process/epoch yields the same serial (no random source).
        let b = generate(&root).unwrap();
        let sa = a
            .split("\"serialNumber\": \"")
            .nth(1)
            .unwrap_or("")
            .split('"')
            .next()
            .unwrap_or("");
        let sb = b
            .split("\"serialNumber\": \"")
            .nth(1)
            .unwrap_or("")
            .split('"')
            .next()
            .unwrap_or("");
        assert_eq!(sa, sb, "serialNumber must not use randomness");
    }

    #[test]
    fn validate_rejects_non_cyclonedx_and_bad_shape() {
        assert!(validate("{}").is_err());
        assert!(validate("not json").is_err());
        let minimal = json!({
            "bomFormat": "CycloneDX",
            "specVersion": "1.5",
            "serialNumber": "urn:uuid:12345678-1234-4234-8234-123456789012",
            "metadata": { "component": { "type": "application", "name": "x", "version": "1", "purl": "pkg:cargo/x@1" } },
            "components": [],
        })
        .to_string();
        assert!(validate(&minimal).is_err(), "empty components must fail");
        let bad_purl = json!({
            "bomFormat": "CycloneDX",
            "specVersion": "1.5",
            "serialNumber": "urn:uuid:12345678-1234-4234-8234-123456789012",
            "metadata": { "component": { "type": "application", "name": "x", "version": "1", "purl": "pkg:cargo/x@1" } },
            "components": [{ "type": "library", "name": "y", "version": "1", "purl": "not-a-purl" }],
        })
        .to_string();
        assert!(validate(&bad_purl).is_err(), "non-purl component must fail");
    }

    #[test]
    fn generate_rejects_a_missing_lockfile() {
        let dir = std::env::temp_dir().join(format!("myterm-sbom-missing-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let err = generate(&dir).unwrap_err();
        assert!(err.contains("Cargo.lock"), "got {err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn check_passes_when_the_file_matches_and_fails_when_it_is_stale() {
        let root = repo_root();
        let dir = std::env::temp_dir().join(format!("myterm-sbom-check-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let out = dir.join("sbom.json");
        run(&root, Some(&out), false).unwrap();
        run(&root, Some(&out), true).unwrap(); // fresh: matches
        std::fs::write(&out, "{}\n").unwrap();
        assert!(
            run(&root, Some(&out), true).is_err(),
            "stale file must fail --check"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
