//! TOOL-001: TLS inspection against a local TLS server (self-signed leaf, and a leaf signed by a test CA).

use myterm_nettools::tls::inspect_with_trust;
use myterm_tlstrust::{Trust, sha256_fingerprint};
use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection};
use std::io::Write;
use std::net::TcpListener;
use std::sync::Arc;
use std::time::Duration;

struct Leaf {
    der: CertificateDer<'static>,
    key: PrivateKeyDer<'static>,
}

fn self_signed(name: &str) -> Leaf {
    let key = KeyPair::generate().unwrap();
    let cert = CertificateParams::new(vec![name.to_string()])
        .unwrap()
        .self_signed(&key)
        .unwrap();
    Leaf {
        der: cert.der().clone(),
        key: PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der())),
    }
}

fn ca_and_leaf(name: &str) -> (CertificateDer<'static>, Leaf) {
    let ca_key = KeyPair::generate().unwrap();
    let mut ca_params = CertificateParams::new(Vec::<String>::new()).unwrap();
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let ca = ca_params.self_signed(&ca_key).unwrap();
    let issuer = Issuer::new(ca_params, ca_key);
    let key = KeyPair::generate().unwrap();
    let leaf = CertificateParams::new(vec![name.to_string()])
        .unwrap()
        .signed_by(&key, &issuer)
        .unwrap();
    (
        ca.der().clone(),
        Leaf {
            der: leaf.der().clone(),
            key: PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der())),
        },
    )
}

/// A one-connection TLS server on loopback. The server side handshake runs in its own thread and its error (the
/// client refusing the certificate) is ignored.
fn serve(leaf: &Leaf) -> u16 {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let cfg = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![leaf.der.clone()], leaf.key.clone_key())
        .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let Ok((sock, _)) = listener.accept() else {
            return;
        };
        let Ok(conn) = ServerConnection::new(Arc::new(cfg)) else {
            return;
        };
        let mut stream = rustls::StreamOwned::new(conn, sock);
        let _ = stream.flush();
        std::thread::sleep(Duration::from_millis(100));
    });
    port
}

#[test]
fn an_untrusted_self_signed_certificate_is_still_described_with_the_reason() {
    let leaf = self_signed("127.0.0.1");
    let port = serve(&leaf);
    let report = inspect_with_trust("127.0.0.1", port, Duration::from_secs(5), &Trust::Platform)
        .expect("untrusted certificate is reported, not an error");
    assert!(!report.trusted);
    assert!(report.trust_error.is_some(), "reason missing");
    assert_eq!(report.cert.sha256, sha256_fingerprint(&leaf.der));
    assert!(!report.cert.subject.is_empty());
    assert!(!report.cert.issuer.is_empty());
    assert!(report.cert.sans.iter().any(|s| s == "127.0.0.1"));
    assert!(report.cert.not_before.is_some() && report.cert.not_after.is_some());
    assert_eq!((report.host.as_str(), report.port), ("127.0.0.1", port));
}

#[test]
fn a_leaf_signed_by_a_trusted_root_reports_version_and_cipher() {
    let (ca, leaf) = ca_and_leaf("localhost");
    let port = serve(&leaf);
    let report = inspect_with_trust(
        "localhost",
        port,
        Duration::from_secs(5),
        &Trust::Roots(vec![ca]),
    )
    .expect("trusted handshake");
    assert!(report.trusted, "trust error: {:?}", report.trust_error);
    assert_eq!(report.cert.sha256, sha256_fingerprint(&leaf.der));
    let version = report.version.expect("TLS version");
    assert!(version == "TLSv1.3" || version == "TLSv1.2", "{version}");
    assert!(report.cipher.is_some(), "cipher suite missing");
    assert!(report.cert.sans.iter().any(|s| s == "localhost"));
}

#[test]
fn a_closed_port_is_an_error_not_a_report() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let err = inspect_with_trust(
        "127.0.0.1",
        port,
        Duration::from_millis(500),
        &Trust::Platform,
    )
    .expect_err("no server on the port");
    assert!(err.contains("couldn't connect"), "{err}");
}
