//! SSH-015: legacy algorithms are never enabled implicitly and a per-host opt-in enables exactly the chosen
//! algorithms. These tests use the in-process russh server with an RSA SHA-1 host key, SHA-1 KEX and CBC.

mod support;

use myterm_ssh::{AgentSource, ConnectConfig, HopConfig, KnownHosts, LegacyAlgorithms, connect};
use russh::MethodKind;
use std::path::{Path, PathBuf};
use std::time::Duration;
use support::*;

fn cfg(server: &TestServer, known_hosts: &Path, legacy: LegacyAlgorithms) -> ConnectConfig {
    let mut c = ConnectConfig::new(
        HopConfig::new("127.0.0.1", server.port(), "tester"),
        vec![known_hosts.to_path_buf()],
    );
    c.agent = AgentSource::Disabled;
    c.timeout = Duration::from_secs(10);
    c.target.legacy = legacy;
    c
}

fn tmp() -> (tempfile::TempDir, PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let kh = d.path().join("known_hosts");
    (d, kh)
}

fn trust(kh: &Path, s: &TestServer) {
    KnownHosts::add(kh, "127.0.0.1", s.port(), &s.host_key, false).unwrap();
}

fn legacy_server() -> TestServer {
    TestServer::start(
        7,
        ServerOpts {
            methods: vec![MethodKind::Password],
            password: Some("test".into()),
            rsa_host_key: true,
            kex: Some(vec![russh::kex::DH_G14_SHA1]),
            key: Some(vec![russh::keys::Algorithm::Rsa { hash: None }]),
            ciphers: Some(vec![russh::cipher::AES_256_CBC]),
            ..Default::default()
        },
    )
}

/// A server that offers only legacy algorithms in every family: SHA-1 ssh-rsa host key, SHA-1 KEX and CBC cipher
/// with a SHA-1 MAC (SSH-015 acceptance 1, REG-039).
fn combined_legacy_server() -> TestServer {
    TestServer::start(
        13,
        ServerOpts {
            methods: vec![MethodKind::Password],
            password: Some("test".into()),
            rsa_host_key: true,
            kex: Some(vec![russh::kex::DH_G14_SHA1, russh::kex::DH_G1_SHA1]),
            key: Some(vec![russh::keys::Algorithm::Rsa { hash: None }]),
            ciphers: Some(vec![russh::cipher::AES_256_CBC]),
            mac: Some(vec![russh::mac::HMAC_SHA1]),
            ..Default::default()
        },
    )
}

fn modern_server() -> TestServer {
    TestServer::start(
        11,
        ServerOpts {
            methods: vec![MethodKind::Password],
            password: Some("test".into()),
            ..Default::default()
        },
    )
}

#[tokio::test]
async fn default_refuses_a_server_that_only_offers_legacy_algorithms() {
    let server = legacy_server();
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let err = connect(
        cfg(&server, &kh, LegacyAlgorithms::default()),
        ScriptBroker::new(vec![]),
    )
    .await
    .expect_err("default must refuse a legacy-only server");
    let text = err.to_string();
    assert!(
        text.contains("diffie-hellman-group14-sha1")
            || text.contains("No common")
            || text.contains("no common"),
        "error should name the missing legacy KEX: {text}"
    );
}

#[tokio::test]
async fn per_host_opt_in_enables_only_the_chosen_algorithms() {
    let server = legacy_server();
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let conn = connect(
        cfg(
            &server,
            &kh,
            LegacyAlgorithms {
                ssh_rsa_host_key: true,
                kex_dh_group14_sha1: true,
                cbc_ciphers: true,
                ..Default::default()
            },
        ),
        ScriptBroker::new(vec![password("test")]),
    )
    .await
    .expect("opt-in must connect");
    let used = &conn.hops()[0].legacy_used;
    assert!(
        used.iter().any(|s| s.contains("ssh-rsa")),
        "SHA-1 host key used: {used:?}"
    );
    assert!(
        used.iter()
            .any(|s| s.contains("diffie-hellman-group14-sha1")),
        "SHA-1 KEX used: {used:?}"
    );
    assert!(
        used.iter().any(|s| s.contains("aes256-cbc")),
        "CBC cipher used: {used:?}"
    );
    // The opt-in did not enable anything beyond the three switches: no SHA-1 user signature can appear here
    // because the test authenticated with a password, and no other algorithm was negotiated.
    assert_eq!(used.len(), 3, "unexpected extra legacy algorithm: {used:?}");
}

#[tokio::test]
async fn per_host_opt_in_enables_sha1_mac_only() {
    let server = TestServer::start(
        21,
        ServerOpts {
            methods: vec![MethodKind::Password],
            password: Some("test".into()),
            ciphers: Some(vec![russh::cipher::AES_256_CTR]),
            mac: Some(vec![russh::mac::HMAC_SHA1]),
            ..Default::default()
        },
    );
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let err = connect(
        cfg(&server, &kh, LegacyAlgorithms::default()),
        ScriptBroker::new(vec![]),
    )
    .await
    .expect_err("default must refuse a SHA-1-MAC-only server");
    assert!(
        err.to_string().contains("hmac-sha1") || err.to_string().contains("No common"),
        "error should name the missing MAC: {err}"
    );

    let conn = connect(
        cfg(
            &server,
            &kh,
            LegacyAlgorithms {
                hmac_sha1: true,
                ..Default::default()
            },
        ),
        ScriptBroker::new(vec![password("test")]),
    )
    .await
    .expect("SHA-1 MAC opt-in must connect");
    let used = &conn.hops()[0].legacy_used;
    assert_eq!(used.len(), 1, "unexpected algorithms: {used:?}");
    assert!(used[0].contains("hmac-sha1"), "{used:?}");
}

/// SSH-015 acceptance 1 (REG-039): a combined legacy-only server fails by default, and the one error names every
/// legacy family the hop keeps off (not only the KEX family russh stops at first).
#[tokio::test]
async fn combined_legacy_server_refusal_names_every_missing_family() {
    let server = combined_legacy_server();
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let err = connect(
        cfg(&server, &kh, LegacyAlgorithms::default()),
        ScriptBroker::new(vec![]),
    )
    .await
    .expect_err("default must refuse a combined legacy-only server");
    let text = err.to_string();
    for name in [
        "diffie-hellman-group14-sha1",
        "diffie-hellman-group1-sha1",
        "ssh-rsa",
        "aes256-cbc",
        "hmac-sha1",
    ] {
        assert!(text.contains(name), "error must name {name}: {text}");
    }
    assert!(
        text.contains("No common Kex"),
        "the first failure is the KEX refusal: {text}"
    );
}

/// SSH-015 acceptance 1/2: the switches are independent and stepwise; each refusal names the next family the
/// combined server needs, and with every family opted in the connection uses exactly those four legacy algorithms.
#[tokio::test]
async fn combined_legacy_server_needs_each_switch_and_reports_all_four() {
    let server = combined_legacy_server();
    let (_d, kh) = tmp();
    trust(&kh, &server);
    // Only KEX allowed: the handshake now stops at the SHA-1 host key and names it.
    let err = connect(
        cfg(
            &server,
            &kh,
            LegacyAlgorithms {
                kex_dh_group1_sha1: true,
                kex_dh_group14_sha1: true,
                ..Default::default()
            },
        ),
        ScriptBroker::new(vec![]),
    )
    .await
    .expect_err("SHA-1 host key is still refused");
    assert!(
        err.to_string().contains("ssh-rsa"),
        "error must name the missing SHA-1 host key: {err}"
    );
    let conn = connect(
        cfg(
            &server,
            &kh,
            LegacyAlgorithms {
                ssh_rsa_host_key: true,
                kex_dh_group1_sha1: true,
                kex_dh_group14_sha1: true,
                cbc_ciphers: true,
                hmac_sha1: true,
                ..Default::default()
            },
        ),
        ScriptBroker::new(vec![password("test")]),
    )
    .await
    .expect("all five switches must connect to the combined legacy server");
    let used = &conn.hops()[0].legacy_used;
    assert_eq!(
        used.len(),
        4,
        "exactly four legacy algorithms used: {used:?}"
    );
    for part in [
        "diffie-hellman-group14-sha1",
        "ssh-rsa",
        "aes256-cbc",
        "hmac-sha1",
    ] {
        assert!(
            used.iter().any(|u| u.contains(part)),
            "{part} must be reported as used: {used:?}"
        );
    }
}

/// SSH-015 acceptance 2 (REG-055): the opt-in applies to its own session only; another connection to the same
/// legacy server with the default switches is still refused, and a modern host keeps its defaults.
#[tokio::test]
async fn legacy_opt_in_never_leaks_to_another_session_or_host() {
    let legacy = combined_legacy_server();
    let modern = modern_server();
    let (_d, kh) = tmp();
    trust(&kh, &legacy);
    trust(&kh, &modern);
    let opted_in = LegacyAlgorithms {
        ssh_rsa_host_key: true,
        kex_dh_group14_sha1: true,
        cbc_ciphers: true,
        hmac_sha1: true,
        ..Default::default()
    };
    connect(
        cfg(&legacy, &kh, opted_in),
        ScriptBroker::new(vec![password("test")]),
    )
    .await
    .expect("opted-in host connects");
    let err = connect(
        cfg(&legacy, &kh, LegacyAlgorithms::default()),
        ScriptBroker::new(vec![]),
    )
    .await
    .expect_err("default session must not inherit the opt-in");
    assert!(err.to_string().contains("diffie-hellman"), "{err}");
    let conn = connect(
        cfg(&modern, &kh, LegacyAlgorithms::default()),
        ScriptBroker::new(vec![password("test")]),
    )
    .await
    .expect("modern host connects by default");
    assert!(
        conn.hops()[0].legacy_used.is_empty(),
        "modern host must not report legacy use: {:?}",
        conn.hops()[0].legacy_used
    );
}

#[tokio::test]
async fn default_still_connects_to_modern_servers_without_legacy() {
    let server = modern_server();
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let conn = connect(
        cfg(&server, &kh, LegacyAlgorithms::default()),
        ScriptBroker::new(vec![password("test")]),
    )
    .await
    .expect("modern server must still connect by default");
    assert!(
        conn.hops()[0].legacy_used.is_empty(),
        "default connection must not report legacy algorithms: {:?}",
        conn.hops()[0].legacy_used
    );
}
