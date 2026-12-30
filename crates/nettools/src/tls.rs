//! TLS inspection (TOOL-001): connects to `host:port`, completes a TLS 1.2+ handshake and describes the connection
//! and the server's certificate (subject, issuer, names, validity, SHA-256 fingerprint).
//!
//! Trust is the operating system store (`myterm-tlstrust`, the same verifier as FTPS and RDP). An untrusted
//! certificate (self-signed, private CA, wrong name, expired) is not an error here: the report still describes it,
//! with `trusted = false` and the reason, because inspecting such a certificate is a common job of this tool. No
//! application data is ever sent: the handshake ends the exchange.

use myterm_tlstrust::{self as tlstrust, CertFailure, CertInfo, TlsTrust, Trust};
use std::io::Write;
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

/// What the TLS tool reports for one server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TlsReport {
    pub host: String,
    pub port: u16,
    /// Address the connection went to.
    pub peer: Option<IpAddr>,
    /// Negotiated TLS version (`TLSv1.3`, `TLSv1.2`); `None` when the handshake was refused.
    pub version: Option<String>,
    /// Negotiated cipher suite; `None` when the handshake was refused.
    pub cipher: Option<String>,
    /// Whether the operating system trusts the certificate for this host name.
    pub trusted: bool,
    /// Why the certificate is not trusted (`None` when `trusted`).
    pub trust_error: Option<String>,
    /// The server's certificate (escaped text from `myterm-tlstrust`).
    pub cert: CertInfo,
}

/// Inspects `host:port` with the operating system trust store.
pub fn inspect(host: &str, port: u16, timeout: Duration) -> Result<TlsReport, String> {
    inspect_with_trust(host, port, timeout, &Trust::Platform)
}

/// Inspects `host:port` with a chosen trust setting (tests use private roots).
pub fn inspect_with_trust(
    host: &str,
    port: u16,
    timeout: Duration,
    trust_roots: &Trust,
) -> Result<TlsReport, String> {
    let trust = TlsTrust::new(host, trust_roots, None).map_err(|e| e.to_string())?;
    let addrs: Vec<SocketAddr> = (host, port)
        .to_socket_addrs()
        .map_err(|e| format!("couldn't resolve {host}: {e}"))?
        .collect();
    if addrs.is_empty() {
        return Err(format!("{host} has no addresses"));
    }
    let mut last_err = None;
    let mut tcp = None;
    for addr in &addrs {
        match TcpStream::connect_timeout(addr, timeout) {
            Ok(s) => {
                tcp = Some(s);
                break;
            }
            Err(e) => last_err = Some(format!("couldn't connect to {addr}: {e}")),
        }
    }
    let Some(tcp) = tcp else {
        return Err(last_err.unwrap_or_else(|| format!("couldn't connect to {host}:{port}")));
    };
    let _ = tcp.set_read_timeout(Some(timeout));
    let _ = tcp.set_write_timeout(Some(timeout));
    let peer = tcp.peer_addr().ok().map(|a| a.ip());
    let conn = rustls::ClientConnection::new(trust.config.clone(), trust.name.clone())
        .map_err(|e| format!("couldn't start TLS: {e}"))?;
    let mut stream = rustls::StreamOwned::new(conn, tcp);
    // rustls completes the handshake on the first flush.
    match stream.flush() {
        Ok(()) => {
            let version = stream.conn.protocol_version().map(|v| {
                use rustls::ProtocolVersion as V;
                match v {
                    V::TLSv1_2 => "TLSv1.2".to_string(),
                    V::TLSv1_3 => "TLSv1.3".to_string(),
                    other => format!("{other:?}"),
                }
            });
            let cipher = stream
                .conn
                .negotiated_cipher_suite()
                .map(|s| format!("{:?}", s.suite()));
            let der = trust
                .accepted_certificate()
                .ok_or_else(|| "the server sent no certificate".to_string())?;
            Ok(TlsReport {
                host: host.to_string(),
                port,
                peer,
                version,
                cipher,
                trusted: true,
                trust_error: None,
                cert: tlstrust::describe(&der, String::new()),
            })
        }
        Err(e) => {
            trust.handshake_failed();
            let failure = trust.take_failure();
            match failure {
                Some(CertFailure::Untrusted(info)) => Ok(TlsReport {
                    host: host.to_string(),
                    port,
                    peer,
                    version: None,
                    cipher: None,
                    trusted: false,
                    trust_error: Some(info.error.clone()),
                    cert: info,
                }),
                Some(CertFailure::Changed { presented, .. }) => Ok(TlsReport {
                    host: host.to_string(),
                    port,
                    peer,
                    version: None,
                    cipher: None,
                    trusted: false,
                    trust_error: Some(presented.error.clone()),
                    cert: presented,
                }),
                None => Err(tlstrust::describe_handshake_io_error(&e)),
            }
        }
    }
}

/// `YYYY-MM-DD HH:MM:SS UTC` for a Unix timestamp (UTC, no leap seconds), the form shown on the report.
pub fn format_utc(ts: i64) -> String {
    let days = ts.div_euclid(86_400);
    let secs = ts.rem_euclid(86_400);
    // Howard Hinnant's civil_from_days, shifted to the Unix epoch.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC",
        secs / 3_600,
        (secs % 3_600) / 60,
        secs % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_dates() {
        assert_eq!(format_utc(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(format_utc(951_782_400), "2000-02-29 00:00:00 UTC");
        assert_eq!(format_utc(1_787_000_000), "2026-08-17 20:53:20 UTC");
        assert_eq!(format_utc(-1), "1969-12-31 23:59:59 UTC");
    }
}
