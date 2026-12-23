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
