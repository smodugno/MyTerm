//! Windows only: embeds the app icon and the version resource (Explorer › Properties › Details) into MyTerm.exe.
//! The version comes from `myterm_VERSION` (set by the release workflow from the tag), else the crate version.
//! The icon, packaging/windows/MyTerm.ico, is written by packaging/icon/build.sh (docs/design/APP_ICON.md).

fn main() {
    println!("cargo:rerun-if-env-changed=myterm_VERSION");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../packaging/windows/MyTerm.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let version = std::env::var("myterm_VERSION")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| std::env::var("CARGO_PKG_VERSION").expect("cargo sets it"));
    let [major, minor, patch] = numeric_version(&version);
    let manifest =
        std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets it"));
    // Not canonicalized: on Windows that gives a `\\?\` path, which rc.exe does not take.
    let icon = manifest
        .join("..")
        .join("..")
        .join("packaging")
        .join("windows")
        .join("MyTerm.ico");
    // rc.exe string literals: backslashes doubled, quotes doubled.
    let rc_str = |s: &str| s.replace('\\', "\\\\").replace('"', "\"\"");
    let rc = format!(
        r#"#pragma code_page(65001)
1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "Pavel Stegnii"
      VALUE "FileDescription", "MyTerm"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "MyTerm"
      VALUE "LegalCopyright", "(c) 2026 Pavel Stegnii and MyTerm contributors. Apache-2.0."
      VALUE "OriginalFilename", "MyTerm.exe"
      VALUE "ProductName", "MyTerm"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
        icon = rc_str(&icon.display().to_string()),
        version = rc_str(&version),
    );
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("cargo sets it"))
        .join("MyTerm.rc");
    std::fs::write(&out, rc).expect("write MyTerm.rc");
    embed_resource::compile(&out, embed_resource::NONE)
        .manifest_optional()
        .expect("compile the Windows resource (rc.exe from the Windows SDK)");
}

/// `0.4.0`, `0.4.0-rc.1`, `0.0.0-dev+abc1234` → `[0, 4, 0]` (a part that isn't a 16-bit number becomes 0).
fn numeric_version(v: &str) -> [u16; 3] {
    let core = v.split(['-', '+']).next().unwrap_or("");
    let mut parts = core.split('.').map(|p| p.parse::<u16>().unwrap_or(0));
    [
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    ]
}
