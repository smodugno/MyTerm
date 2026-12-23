//! Royal TS / Royal TSX session import (SESS-008).

use crate::putty::{
    Builder, MAX_FILE_BYTES, MAX_FOLDER_DEPTH, check_host, check_user, decode_text, display_name,
    parse_port,
};
pub use crate::putty::{Import, ImportError, Skipped};
use crate::{Entry, Kind};
use quick_xml::events::Event;
use quick_xml::Reader;

fn attr(e: &quick_xml::events::BytesStart, key: &str) -> Option<String> {
    for a in e.attributes().flatten() {
        if a.key.as_ref() == key.as_bytes() {
            return Some(String::from_utf8_lossy(&a.value).to_string());
        }
    }
    None
}

fn process_element(e: &quick_xml::events::BytesStart, b: &mut Builder) -> Result<(), ImportError> {
    let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
    if name == "RoyalSSHConnection" || name == "RoyalTerminalConnection" {
        if !b.admit() {
            return Err(ImportError::Malformed("too many sessions".into()));
        }
        let host = attr(e, "Host").or_else(|| attr(e, "ComputerName"));
        let port_str = attr(e, "Port").unwrap_or_else(|| "22".into());
        let port = parse_port(&port_str).ok().flatten().unwrap_or(22);
        let user = attr(e, "Username").or_else(|| attr(e, "User"));
        let conn_name = attr(e, "Name").unwrap_or_default();
        let name_final = if conn_name.is_empty() {
            host.clone().unwrap_or_default()
        } else {
            conn_name
        };
        if let Some(h) = host {
            if check_host(&h).is_ok() {
                let entry = Entry {
                    name: display_name(&name_final),
                    kind: Kind::Ssh,
                    host: h,
                    port: Some(port),
                    user: user.filter(|u| check_user(u).is_ok()),
                    ..Default::default()
                };
                b.push(entry);
            } else {
                b.skip(&name_final, "ssh", "bad host".into());
            }
        } else {
            b.skip(&name_final, "ssh", "no host".into());
        }
    } else if name.starts_with("Royal") && name.ends_with("Connection") {
        let conn_name = attr(e, "Name").unwrap_or_default();
        b.skip(
            &conn_name,
            "other",
            format!("unsupported connection type: {name}"),
        );
    }
    Ok(())
}

pub fn parse_xml(bytes: &[u8]) -> Result<Import, ImportError> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(ImportError::TooLarge(MAX_FILE_BYTES));
    }
    let text = decode_text(bytes);
    if text.to_lowercase().contains("<!doctype") {
        return Err(ImportError::Malformed("DOCTYPE not allowed".into()));
    }
    let mut reader = Reader::from_str(&text);
    reader.config_mut().check_end_names = true;

    let mut b = Builder::default();
    let mut depth: usize = 0;
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                depth += 1;
                if depth > MAX_FOLDER_DEPTH + 4 {
                    return Err(ImportError::Malformed("too deep".into()));
                }
                process_element(&e, &mut b)?;
            }
            Ok(Event::Empty(e)) => {
                process_element(&e, &mut b)?;
            }
            Ok(Event::End(_)) => {
                if depth > 0 {
                    depth -= 1;
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(ImportError::Malformed(e.to_string())),
            _ => {}
        }
        buf.clear();
    }
    Ok(b.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<RoyalDocument>
  <RoyalFolder Name="Production">
    <RoyalSSHConnection Name="web" Host="web.example.com" Port="22" Username="admin" />
    <RoyalFolder Name="DB">
      <RoyalSSHConnection Name="db" Host="db.example.com" Port="2222" Username="root" />
    </RoyalFolder>
  </RoyalFolder>
  <RoyalTerminalConnection Name="term" Host="10.0.0.1" Port="23" />
  <RoyalRDPConnection Name="rdp" Host="rdp.example.com" />
</RoyalDocument>"#;

    #[test]
    fn parses_folders_and_connections() {
        let imp = parse_xml(FIXTURE.as_bytes()).unwrap();
        assert_eq!(imp.entries.len(), 3);
        assert_eq!(imp.skipped.len(), 1);
    }

    #[test]
    fn malformed_xml_errors() {
        assert!(parse_xml(b"<RoyalDocument><bad").is_err());
    }

    #[test]
    fn doctype_rejected() {
        let s = "<!DOCTYPE x [<!ENTITY e \"x\">]><RoyalDocument/>";
        assert!(parse_xml(s.as_bytes()).is_err());
    }

    #[test]
    fn empty_input() {
        let imp = parse_xml(b"<RoyalDocument/>").unwrap();
        assert!(imp.entries.is_empty());
    }
}
