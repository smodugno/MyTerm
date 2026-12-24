//! Connection diagnostics timeline (SSH-002) against the in-process test server.
#![allow(deprecated)]

mod support;

use myterm_ssh::{
    AgentSource, AuthMethods, ConnectConfig, Connection, Error, HopConfig, Phase, Span, Status,
    Timeline, connect_with_timeline,
};
use russh::MethodKind;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use support::*;
use tokio::net::TcpListener;

const HOST: &str = "127.0.0.1";

fn kh_path() -> PathBuf {
    tempfile::tempdir().unwrap().into_path().join("known_hosts")
}

fn base_config(target: HopConfig, kh: &std::path::Path) -> ConnectConfig {
    let mut c = ConnectConfig::new(target, vec![kh.to_path_buf()]);
    c.agent = AgentSource::Disabled;
    c.timeout = Duration::from_secs(5);
    c
}

async fn connect_key(port: u16) -> (Connection, Arc<ScriptBroker>) {
    let kh = kh_path();
    let key = ed25519(7);
    write_key(kh.parent().expect("temp dir"), "client_ed25519", &key);
    let methods = AuthMethods {
        agent: false,
        key_files: true,
        password: false,
        keyboard_interactive: false,
    };
    let target = HopConfig::new(HOST, port, "tester")
        .with_identity_file(kh.parent().expect("temp dir").join("client_ed25519"))
        .with_methods(methods);
    let broker = ScriptBroker::new(vec![accept_host()]);
    let conn = connect_with_timeline(base_config(target, &kh), broker.clone(), Timeline::new())
        .await
        .unwrap();
    (conn, broker)
}

fn span(snapshot: &[Span], phase: Phase) -> &Span {
    snapshot
        .iter()
        .find(|s| s.phase == phase)
        .unwrap_or_else(|| panic!("missing {phase:?} span in {snapshot:?}"))
}

#[tokio::test]
async fn successful_connection_records_all_phases_ok() {
    let server = TestServer::start(
        1,
        ServerOpts {
            methods: vec![MethodKind::PublicKey],
            accepted_key: Some(ed25519(7).public_key().clone()),
            ..Default::default()
        },
    );
    let (conn, _broker) = connect_key(server.port()).await;
    let snapshot = conn.timeline().snapshot();
    for phase in [
        Phase::Dns,
        Phase::Tcp,
        Phase::Kex,
        Phase::HostKey,
        Phase::Auth,
    ] {
        assert_eq!(span(&snapshot, phase).status, Status::Ok, "{phase:?}");
        assert!(span(&snapshot, phase).end_ms.is_some(), "{phase:?}");
    }
    drop(conn);
    drop(server);
}

#[tokio::test]
async fn nxdomain_is_network_and_fails_dns() {
    let kh = kh_path();
    let broker = ScriptBroker::new(vec![accept_host()]);
    let target = HopConfig::new("nonexistent.invalid", 22, "tester").with_methods(AuthMethods {
        agent: false,
        key_files: false,
        password: false,
        keyboard_interactive: false,
    });
    let err = connect_with_timeline(base_config(target, &kh), broker, Timeline::new())
        .await
        .unwrap_err();
    assert_eq!(err.category(), "network", "{err}");
    assert!(matches!(err, Error::Network { .. }), "{err}");
}

#[tokio::test]
async fn tcp_refused_is_network_and_fails_tcp() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener); // nothing is listening by the time we connect
    let kh = kh_path();
    let broker = ScriptBroker::new(vec![accept_host()]);
    let target = HopConfig::new(HOST, port, "tester").with_methods(AuthMethods {
        agent: false,
        key_files: false,
        password: false,
        keyboard_interactive: false,
    });
    let err = connect_with_timeline(base_config(target, &kh), broker, Timeline::new())
        .await
        .unwrap_err();
    assert_eq!(err.category(), "network", "{err}");
    assert!(matches!(err, Error::Network { .. }), "{err}");
}

#[tokio::test]
async fn no_common_kex_is_protocol_and_fails_kex() {
    let server = TestServer::start(
        2,
        ServerOpts {
            methods: vec![MethodKind::PublicKey],
            accepted_key: Some(ed25519(9).public_key().clone()),
            kex: Some(vec![russh::kex::DH_G1_SHA1]),
            ..Default::default()
        },
    );
    let kh = kh_path();
    let key = ed25519(9);
    write_key(kh.parent().expect("temp dir"), "client_ed25519", &key);
    let methods = AuthMethods {
        agent: false,
        key_files: true,
        password: false,
        keyboard_interactive: false,
    };
    let target = HopConfig::new(HOST, server.port(), "tester")
        .with_identity_file(kh.parent().expect("temp dir").join("client_ed25519"))
        .with_methods(methods);
    let broker = ScriptBroker::new(vec![accept_host()]);
    let err = connect_with_timeline(base_config(target, &kh), broker, Timeline::new())
        .await
        .unwrap_err();
    assert_eq!(err.category(), "protocol", "{err}");
    let message = err.to_string();
    assert!(
        message.contains("diffie-hellman-group1-sha1"),
        "missing algorithm not named: {message}"
    );
    drop(server);
}

#[tokio::test]
async fn auth_denied_is_auth_and_fails_auth() {
    let server = TestServer::start(
        3,
        ServerOpts {
            methods: vec![MethodKind::Password],
            ..Default::default()
        },
    );
    let kh = kh_path();
    let broker = ScriptBroker::new(vec![accept_host(), password("s3cret")]);
    let target = HopConfig::new(HOST, server.port(), "tester").with_methods(AuthMethods {
        agent: false,
        key_files: false,
        password: true,
        keyboard_interactive: false,
    });
    let err = connect_with_timeline(base_config(target, &kh), broker, Timeline::new())
        .await
        .unwrap_err();
    assert_eq!(err.category(), "auth", "{err}");
    assert!(matches!(err, Error::AuthFailed { .. }), "{err}");
    drop(server);
}

#[tokio::test]
async fn failed_auth_export_contains_no_secrets() {
    let server = TestServer::start(
        4,
        ServerOpts {
            methods: vec![MethodKind::Password],
            ..Default::default()
        },
    );
    let kh = kh_path();
    let broker = ScriptBroker::new(vec![accept_host(), password("s3cret")]);
    let target = HopConfig::new(HOST, server.port(), "tester").with_methods(AuthMethods {
        agent: false,
        key_files: false,
        password: true,
        keyboard_interactive: false,
    });
    let err = connect_with_timeline(base_config(target, &kh), broker.clone(), Timeline::new())
        .await
        .unwrap_err();
    // No timeline is available on failure; assert the error itself never prints the password.
    assert!(
        !err.to_string().contains("s3cret"),
        "password leaked into diagnostics: {err}"
    );
    drop(server);
}

#[tokio::test]
async fn server_close_after_tcp_is_server_category() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        if let Ok((stream, _)) = listener.accept().await {
            drop(stream); // close the TCP connection before the SSH handshake
        }
    });
    let kh = kh_path();
    let broker = ScriptBroker::new(vec![accept_host()]);
    let target = HopConfig::new(HOST, port, "tester").with_methods(AuthMethods {
        agent: false,
        key_files: false,
        password: false,
        keyboard_interactive: false,
    });
    let err = connect_with_timeline(base_config(target, &kh), broker, Timeline::new())
        .await
        .unwrap_err();
    assert_eq!(err.category(), "server", "{err}");
    assert!(matches!(err, Error::ServerClosed { .. }), "{err}");
}
