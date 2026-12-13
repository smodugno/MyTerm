//! Read-only mRemoteNG import (SESS-107): its connections file, `confCons.xml`.
//!
//! Format: a root `Connections` element (often `mrng:Connections`) holding nested `Node` elements. A node with
//! `Type="Container"` is a folder, `Type="Connection"` a session; its settings are attributes (`Name`, `Hostname`,
//! `Port`, `Protocol`, `Username`, `Descr`, `Id`, …). `Protocol` is one of mRemoteNG's protocol names: RDP, VNC, SSH1,
//! SSH2, Telnet, Rlogin, RAW, HTTP, HTTPS, PowerShell, IntApp, Winbox. SSH2, Telnet, RDP and VNC are imported; the
//! others are listed as skipped.
//!
//! Inheritance: a node's `InheritUsername`, `InheritPort` or `InheritProtocol` set to `true` takes that value from its
//! folder (which may inherit it from its own folder). At the top level the value would come from mRemoteNG's default
//! connection properties, which are not in this file: it is left unset there.
//!
//! Security (REG-025, untrusted input): never panics; the size, depth, field and session-count limits of
//! [`crate::putty`]; a DOCTYPE is refused and only the five predefined entities and character references are accepted.
//! A file whose whole content is encrypted (`FullFileEncryption="true"`) is refused. Saved passwords are encrypted
//! by mRemoteNG; they are never stored, decoded or decrypted here (ENGINEERING_RULES §5), only counted.

use crate::putty::{
    Builder, MAX_FIELD_BYTES, MAX_FILE_BYTES, MAX_FOLDER_DEPTH, check_host, check_name, check_user,
    decode_text, display_name, parse_port, read_bounded,
};
pub use crate::putty::{Import, ImportError, Skipped};
use crate::{Entry, Kind, Origin};
use quick_xml::XmlVersion;
use quick_xml::events::{BytesStart, Event};
use std::path::Path;

/// XML elements nested deeper than this make the file malformed.
pub const MAX_XML_DEPTH: usize = 64;

/// Values a node passes on to the nodes in it.
#[derive(Clone, Debug, Default)]
struct Inherited {
    user: Option<String>,
    port: Option<String>,
    protocol: Option<String>,
}

enum Frame {
    /// A folder (`Type="Container"`), with what its nodes inherit.
    Folder(String, Inherited),
    /// Anything else (a connection written with an end tag, or an element this importer doesn't know).
    Other,
}

/// Reads and parses the file at `path` (at most [`MAX_FILE_BYTES`]).
pub fn parse_file(path: &Path) -> Result<Import, ImportError> {
    let bytes = read_bounded(path, MAX_FILE_BYTES)
        .map_err(|e| ImportError::Io(path.to_path_buf(), e))?
        .ok_or(ImportError::TooLarge(MAX_FILE_BYTES))?;
    parse_xml(&bytes)
}

/// Parses mRemoteNG's `confCons.xml`.
pub fn parse_xml(bytes: &[u8]) -> Result<Import, ImportError> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(ImportError::TooLarge(MAX_FILE_BYTES));
    }
    let text = decode_text(bytes);
    let mut reader = quick_xml::Reader::from_str(&text);
    reader.config_mut().check_end_names = true;
    let malformed = |why: String| {
        ImportError::Malformed(format!("not a valid mRemoteNG connections file: {why}"))
    };
    let mut b = Builder::default();
    let mut stack: Vec<Frame> = Vec::new();
    let mut saw_root = false;
    loop {
        let event = reader
            .read_event()
            .map_err(|e| malformed(format!("{e} (near byte {})", reader.error_position())))?;
        let (e, empty) = match event {
            Event::DocType(_) => {
                return Err(malformed("DOCTYPE declarations are not allowed".into()));
            }
            Event::Start(e) => (e, false),
            Event::Empty(e) => (e, true),
            Event::End(_) => {
                stack.pop();
                continue;
            }
            Event::GeneralRef(r) => {
                // Only between elements here (attribute values are unescaped separately): a reference to an
                // entity other than the five predefined ones is refused.
                if r.resolve_char_ref()
                    .map_err(|e| malformed(e.to_string()))?
                    .is_none()
                {
                    let name = r.decode().map_err(|e| malformed(e.to_string()))?;
                    if !matches!(name.as_ref(), "amp" | "lt" | "gt" | "quot" | "apos") {
                        return Err(malformed(format!(
                            "unknown entity &{};",
                            display_name(&name)
                        )));
                    }
                }
                continue;
            }
            Event::Eof => {
                if !stack.is_empty() {
                    return Err(malformed("the file is truncated".into()));
                }
                break;
            }
            Event::Text(_)
            | Event::CData(_)
            | Event::Decl(_)
            | Event::Comment(_)
            | Event::PI(_) => {
                continue;
            }
        };
        if stack.len() >= MAX_XML_DEPTH {
            return Err(malformed(format!(
                "nested deeper than {MAX_XML_DEPTH} elements"
            )));
        }
        let local = e.local_name();
        if !saw_root {
            if local.as_ref() != b"Connections" {
                return Err(malformed("the root element isn't Connections".into()));
            }
            saw_root = true;
            if attr(&e, "FullFileEncryption")
                .map_err(&malformed)?
                .is_some_and(|v| is_true(&v))
            {
                return Err(ImportError::Malformed(
                    "the whole file is encrypted: in mRemoteNG turn off \"Encrypt complete connection file\" (Options > Security), save, and import again".into(),
                ));
            }
            if !empty {
                stack.push(Frame::Folder(String::new(), Inherited::default()));
            }
            continue;
        }
        if stack.is_empty() {
            return Err(malformed("more than one root element".into()));
        }
        if local.as_ref() != b"Node" {
            if !empty {
                stack.push(Frame::Other);
            }
            continue;
        }
        // The folder this node is in, and what it inherits from there.
        let (folder, parent) = folders(&stack);
        let get = |k: &str| attr(&e, k).map_err(&malformed);
        let name = get("Name")?.unwrap_or_default();
        let ty = get("Type")?.unwrap_or_default();
        let own = Inherited {
            user: inherit(&e, "Username", parent.user.as_ref()).map_err(&malformed)?,
            port: inherit(&e, "Port", parent.port.as_ref()).map_err(&malformed)?,
            protocol: inherit(&e, "Protocol", parent.protocol.as_ref()).map_err(&malformed)?,
        };
        if ty.eq_ignore_ascii_case("Container") {
            if !empty {
                stack.push(Frame::Folder(name, own));
            }
            continue;
        }
        if !empty {
            stack.push(Frame::Other);
        }
        if !ty.eq_ignore_ascii_case("Connection") {
            continue;
        }
        if !b.admit() {
            continue;
        }
        let node = NodeAttrs {
            name,
            host: get("Hostname")?.unwrap_or_default(),
            notes: get("Descr")?,
            id: get("Id")?,
            password: get("Password")?.is_some_and(|p| !p.is_empty()),
            domain: get("Domain")?.is_some_and(|d| !d.trim().is_empty()),
            putty: get("PuttySession")?.filter(|s| {
                let s = s.trim();
                !s.is_empty() && !s.eq_ignore_ascii_case("Default Settings")
            }),
            vals: own,
        };
        session(&mut b, &folder, node);
    }
    if !saw_root {
        return Err(malformed("no XML element found".into()));
    }
    Ok(b.finish())
}

/// The folder path of the innermost folder on the stack, and what its nodes inherit.
fn folders(stack: &[Frame]) -> (Vec<String>, Inherited) {
    let mut path = Vec::new();
    let mut vals = Inherited::default();
    for f in stack {
        if let Frame::Folder(name, v) = f {
            if !name.is_empty() {
                path.push(name.clone());
            }
            vals = v.clone();
        }
    }
    (path, vals)
}

fn is_true(v: &str) -> bool {
    v.trim().eq_ignore_ascii_case("true")
}

/// An attribute's value, unescaped (only the predefined entities and character references).
fn attr(e: &BytesStart<'_>, key: &str) -> Result<Option<String>, String> {
    match e.try_get_attribute(key) {
        Ok(Some(a)) => a
            .normalized_value(XmlVersion::Implicit1_0)
            .map(|v| Some(v.into_owned()))
            .map_err(|e| e.to_string()),
        Ok(None) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// `key`'s value: the folder's when `Inherit<key>` is true, else the node's own (empty = unset).
fn inherit(
    e: &BytesStart<'_>,
    key: &str,
    parent: Option<&String>,
) -> Result<Option<String>, String> {
    if attr(e, &format!("Inherit{key}"))?.is_some_and(|v| is_true(&v)) {
        return Ok(parent.cloned());
    }
    Ok(attr(e, key)?.filter(|v| !v.trim().is_empty()))
}

struct NodeAttrs {
    name: String,
    host: String,
    notes: Option<String>,
    id: Option<String>,
    password: bool,
    domain: bool,
    putty: Option<String>,
    vals: Inherited,
}

/// mRemoteNG's protocol name as a MyXterm session type, or (label, reason) to skip it.
fn kind(protocol: &str) -> Result<Kind, (String, String)> {
    let p = protocol.trim();
    match p.to_ascii_uppercase().as_str() {
        "SSH2" => Ok(Kind::Ssh),
        "TELNET" => Ok(Kind::Telnet),
        "RDP" => Ok(Kind::Rdp),
        "VNC" => Ok(Kind::Vnc),
        "SSH1" => Err((
            "SSH-1".into(),
            "SSH protocol version 1 is obsolete and not supported".into(),
        )),
        "" => Err((
            "malformed".into(),
            "no protocol (it may be inherited from mRemoteNG's default connection properties)"
                .into(),
        )),
        _ => Err((display_name(p), "this session type isn't imported".into())),
    }
}

/// A stable id: mRemoteNG's own `Id` (a GUID) when it looks like one, else the folder path and name.
fn stable_id(id: Option<&str>, shown: &str) -> String {
    match id.map(str::trim) {
        Some(g)
            if !g.is_empty()
                && g.len() <= 64
                && g.chars().all(|c| c.is_ascii_hexdigit() || c == '-') =>
        {
            format!("mremoteng:{}", g.to_ascii_lowercase())
        }
        _ => format!("mremoteng:{shown}"),
    }
}

fn session(b: &mut Builder, folder: &[String], n: NodeAttrs) {
    let shown = if folder.is_empty() {
        n.name.clone()
    } else {
        format!("{}/{}", folder.join("/"), n.name)
    };
    if let Err(why) = check_name(&n.name) {
        return b.skip(&shown, "malformed", format!("session name {why}"));
    }
    if folder.len() > MAX_FOLDER_DEPTH || folder.iter().any(|p| check_name(p).is_err()) {
        return b.skip(
            &shown,
            "malformed",
            "folder path is too deep, or a folder name is empty, too long or contains control characters"
                .into(),
        );
    }
    let kind = match kind(n.vals.protocol.as_deref().unwrap_or("")) {
        Ok(k) => k,
        Err((label, reason)) => return b.skip(&shown, &label, reason),
    };
    let label = kind.name();
    for (what, v) in [
        ("host", Some(&n.host)),
        ("user name", n.vals.user.as_ref()),
        ("notes", n.notes.as_ref()),
    ] {
        if v.is_some_and(|v| v.len() > MAX_FIELD_BYTES) {
            return b.skip(&shown, label, format!("{what} is longer than 4 KiB"));
        }
    }
    let host = n.host.trim().to_string();
    if let Err(why) = check_host(&host) {
        return b.skip(&shown, label, format!("host {why}"));
    }
    let port = match parse_port(n.vals.port.as_deref().unwrap_or("").trim()) {
        Ok(p) => p,
        Err(why) => return b.skip(&shown, label, why),
    };
    let user = n
        .vals
        .user
        .as_deref()
        .map(str::trim)
        .filter(|u| !u.is_empty())
        .map(str::to_string);
    if let Some(u) = &user
        && let Err(why) = check_user(u)
    {
        return b.skip(&shown, label, format!("user name {why}"));
    }
    let user = match kind {
        Kind::Telnet | Kind::Vnc if user.is_some() => {
            b.unsupported("user name on Telnet and VNC sessions was not imported");
            None
        }
        _ => user,
    };
    let notes = n.notes.filter(|d| !d.trim().is_empty()).map(|d| {
        d.chars()
            .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
            .collect::<String>()
    });
    let id = stable_id(n.id.as_deref(), &shown);
    if !b.claim(&id) {
        return b.skip(
            &shown,
            label,
            "another connection has the same id or name in this folder (the first one was imported)"
                .into(),
        );
    }
    if n.password {
        b.saved_password();
    }
    if n.domain && kind == Kind::Rdp {
        b.unsupported("RDP domain was not imported (type it with the user name, DOMAIN\\user)");
    }
    if n.putty.is_some() {
        b.unsupported("PuTTY saved session (PuttySession) was not applied");
    }
    b.push(Entry {
        id,
        name: n.name,
        folder: folder.to_vec(),
        host,
        user,
        port,
        notes,
        kind,
        origin: Origin::Saved,
        ..Entry::default()
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reason_for<'a>(imp: &'a Import, name: &str) -> &'a str {
        imp.skipped
            .iter()
            .find(|s| s.name == name)
            .map(|s| s.reason.as_str())
            .unwrap_or_else(|| panic!("{name} not skipped: {:?}", imp.skipped))
    }

    /// Invented file in mRemoteNG's layout. The passwords are made-up base64, not real ciphertext.
    const XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<mrng:Connections xmlns:mrng="http://mremoteng.org" Name="Connections" Export="false" EncryptionEngine="AES" BlockCipherMode="GCM" KdfIterations="1000" FullFileEncryption="false" Protected="QUJD" ConfVersion="2.6">
  <Node Name="DC-East" Type="Container" Id="0a0a0a0a-0000-0000-0000-000000000001" Username="ops" Port="2222" Protocol="SSH2" InheritUsername="false" InheritPort="false" InheritProtocol="false">
    <Node Name="Core &amp; Edge" Type="Container" Id="0a0a0a0a-0000-0000-0000-000000000002" InheritUsername="true" InheritPort="true" InheritProtocol="true">
      <Node Name="core-sw" Type="Connection" Id="1B1B1B1B-0000-0000-0000-000000000001" Hostname="192.0.2.1" Password="ZmFrZQ==" Descr="first line" InheritUsername="true" InheritPort="true" InheritProtocol="true" />
      <Node Name="edge-fw" Type="Connection" Id="1b1b1b1b-0000-0000-0000-000000000002" Hostname="192.0.2.2" Username="admin" Port="22" Protocol="SSH2" InheritUsername="false" InheritPort="false" InheritProtocol="false" />
    </Node>
    <Node Name="dc-rdp" Type="Connection" Id="1b1b1b1b-0000-0000-0000-000000000003" Hostname="192.0.2.3" Username="adm" Domain="CORP" Port="3389" Protocol="RDP" InheritUsername="false" />
    <Node Name="intranet" Type="Connection" Id="1b1b1b1b-0000-0000-0000-000000000004" Hostname="intranet.example" Protocol="HTTPS" Port="443" />
    <Node Name="old-box" Type="Connection" Id="1b1b1b1b-0000-0000-0000-000000000005" Hostname="192.0.2.5" Protocol="SSH1" Port="22" />
  </Node>
  <Node Name="console" Type="Connection" Id="1b1b1b1b-0000-0000-0000-000000000006" Hostname="192.0.2.6" Username="root" Protocol="Telnet" Port="23" />
  <Node Name="top-inherits" Type="Connection" Hostname="192.0.2.7" InheritProtocol="true" />
  <Node Name="hostile" Type="Connection" Hostname="-oProxyCommand=x" Protocol="SSH2" />
</mrng:Connections>
"#;

    #[test]
    fn folders_inheritance_and_protocols() {
        let imp = parse_xml(XML.as_bytes()).expect("parses");
        let names: Vec<&str> = imp.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(
            names,
            ["core-sw", "edge-fw", "dc-rdp", "console"],
            "{:?}",
            imp.skipped
        );
        let core = &imp.entries[0];
        assert_eq!(
            core.folder,
            vec!["DC-East".to_string(), "Core & Edge".to_string()]
        );
        // Inherited through two folders.
        assert_eq!(
            (core.kind, core.user.as_deref(), core.port),
            (Kind::Ssh, Some("ops"), Some(2222))
        );
        assert_eq!(core.notes.as_deref(), Some("first line"));
        assert_eq!(core.id, "mremoteng:1b1b1b1b-0000-0000-0000-000000000001");
        let edge = &imp.entries[1];
        assert_eq!((edge.user.as_deref(), edge.port), (Some("admin"), Some(22)));
        let rdp = &imp.entries[2];
        assert_eq!((rdp.kind, rdp.user.as_deref()), (Kind::Rdp, Some("adm")));
        let tn = &imp.entries[3];
        assert_eq!(
            (tn.kind, tn.user.as_deref(), tn.folder.len()),
            (Kind::Telnet, None, 0)
        );
        assert!(reason_for(&imp, "DC-East/intranet").contains("isn't imported"));
        assert!(reason_for(&imp, "DC-East/old-box").contains("version 1"));
        assert!(reason_for(&imp, "top-inherits").contains("default connection properties"));
        assert!(reason_for(&imp, "hostile").starts_with("host starts with '-'"));
        assert_eq!(imp.saved_passwords, 1, "counted, never read");
        let notes = imp.unsupported_fields.join(" | ");
        assert!(notes.contains("RDP domain"), "{notes}");
        assert!(notes.contains("user name on Telnet"), "{notes}");
        for e in &imp.entries {
            let toml = toml::to_string(e).expect("write");
            assert!(!toml.contains("ZmFrZQ"), "{toml}");
        }
        // The same file again: the same ids.
        let again = parse_xml(XML.as_bytes()).expect("parses");
        let ids = |i: &Import| i.entries.iter().map(|e| e.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&imp), ids(&again));
    }

    #[test]
    fn an_encrypted_file_and_other_xml_are_refused() {
        let enc = r#"<Connections Name="Connections" FullFileEncryption="True" ConfVersion="2.6">QUJD</Connections>"#;
        let e = parse_xml(enc.as_bytes()).expect_err("refused");
        assert!(e.to_string().contains("whole file is encrypted"), "{e}");
        let other = r#"<VanDyke><key name="Sessions"/></VanDyke>"#;
        assert!(
            parse_xml(other.as_bytes())
                .expect_err("refused")
                .to_string()
                .contains("root element")
        );
        assert!(matches!(parse_xml(b""), Err(ImportError::Malformed(_))));
    }

    /// REG-025: entity tricks, deep nesting, truncation and huge files are refused without a crash.
    #[test]
    fn hostile_xml_is_refused() {
        let bomb = r#"<?xml version="1.0"?><!DOCTYPE lolz [<!ENTITY lol "lol">]><Connections><Node Name="&lol;" Type="Connection" Hostname="h" Protocol="SSH2"/></Connections>"#;
        assert!(
            parse_xml(bomb.as_bytes())
                .expect_err("refused")
                .to_string()
                .contains("DOCTYPE")
        );
        let ent = r#"<Connections><Node Name="&lol;" Type="Connection" Hostname="h" Protocol="SSH2"/></Connections>"#;
        assert!(parse_xml(ent.as_bytes()).is_err());
        let deep = format!(
            "<Connections>{}{}</Connections>",
            "<Node Type=\"Container\" Name=\"f\">".repeat(MAX_XML_DEPTH + 1),
            "</Node>".repeat(MAX_XML_DEPTH + 1)
        );
        assert!(
            parse_xml(deep.as_bytes())
                .expect_err("refused")
                .to_string()
                .contains("deeper")
        );
        assert!(parse_xml(b"<Connections><Node Type=\"Container\" Name=\"f\">").is_err());
        assert!(matches!(
            parse_xml(&vec![b' '; MAX_FILE_BYTES + 1]),
            Err(ImportError::TooLarge(_))
        ));
        let long = format!(
            "<Connections><Node Name=\"x\" Type=\"Connection\" Hostname=\"{}\" Protocol=\"SSH2\"/></Connections>",
            "a".repeat(MAX_FIELD_BYTES + 1)
        );
        let imp = parse_xml(long.as_bytes()).expect("parses");
        assert!(imp.entries.is_empty() && reason_for(&imp, "x").contains("longer"));
    }
}
