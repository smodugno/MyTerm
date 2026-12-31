//! Engine tests against an in-process russh server: host-key policy, broker call order and limits, auth order, jump
//! chains, channels, forwards and cleanup. They run everywhere (no Docker, no network beyond loopback).

mod support;

use myterm_ssh::{
    AgentSource, Answer, AuthMethods, ChannelEvent, ConnectConfig, Error, HopConfig, HostKeyStatus,
    KeyFileProblem, KnownHosts, LocalForward, Notice, PromptKind, PromptKindTag, Pty, Secret,
    connect,
};
use russh::MethodKind;
use russh::keys::ssh_key::PrivateKey;
use std::path::{Path, PathBuf};
use std::time::Duration;
use support::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const USER: &str = "tester";

fn cfg(server: &TestServer, known_hosts: &Path) -> ConnectConfig {
    let mut c = ConnectConfig::new(
        HopConfig::new("127.0.0.1", server.port(), USER),
        vec![known_hosts.to_path_buf()],
    );
    // Never touch the developer's real agent from tests.
    c.agent = AgentSource::Disabled;
    c.timeout = Duration::from_secs(5);
    c
}

fn trust(known_hosts: &Path, server: &TestServer) {
    KnownHosts::add(
        known_hosts,
        "127.0.0.1",
        server.port(),
        &server.host_key,
        false,
    )
    .unwrap();
}

fn password_server(pw: &str) -> TestServer {
    TestServer::start(
        1,
        ServerOpts {
            methods: vec![MethodKind::Password],
            password: Some(pw.into()),
            ..Default::default()
        },
    )
}

fn tmp() -> (tempfile::TempDir, PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let kh = d.path().join("known_hosts");
    (d, kh)
}

#[tokio::test]
async fn unknown_host_key_is_asked_first_and_not_persisted() {
    let server = password_server("pw1");
    let (_d, kh) = tmp();
    let broker = ScriptBroker::new(vec![accept_host(), password("pw1")]);
    let conn = connect(cfg(&server, &kh), broker.clone()).await.unwrap();

    let seen = broker.seen();
    assert_eq!(seen.len(), 2);
    match &seen[0].kind {
        PromptKind::HostKey {
            fingerprint,
            algorithm,
        } => {
            assert_eq!(fingerprint, &server.host_key.fingerprint());
            assert_eq!(algorithm, "ssh-ed25519");
        }
        other => panic!("host key must be asked first, got {other:?}"),
    }
    assert_eq!(seen[1].kind, PromptKind::Password);
    assert!(
        seen[1].host_key_first_use,
        "vault must learn this was a first use"
    );
    assert!(seen[1].hop.is_target());
    assert_eq!(seen[1].hop.port, server.port());

    // Accepting connects once; nothing was written.
    assert!(!kh.exists());
    let new: Vec<_> = conn.new_host_keys().collect();
    assert_eq!(new.len(), 1);
    assert_eq!(new[0].host_key, server.host_key);

    // Persisting is a separate explicit call; afterwards no host-key prompt.
    KnownHosts::add(
        &kh,
        &new[0].label.host,
        new[0].label.port,
        &new[0].host_key,
        true,
    )
    .unwrap();
    drop(conn);
    let broker2 = ScriptBroker::new(vec![password("pw1")]);
    let conn2 = connect(cfg(&server, &kh), broker2.clone()).await.unwrap();
    assert_eq!(broker2.kinds(), vec![(0, PromptKindTag::Password)]);
    assert!(!broker2.seen()[0].host_key_first_use);
    assert_eq!(conn2.hops()[0].host_key_status, HostKeyStatus::Known);
}

#[tokio::test]
async fn rejecting_unknown_host_key_sends_nothing() {
    let server = password_server("pw1");
    let (_d, kh) = tmp();
    let broker = ScriptBroker::new(vec![(PromptKindTag::HostKey, Answer::Cancel)]);
    let err = connect(cfg(&server, &kh), broker.clone())
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Cancelled { .. }), "{err}");
    assert_eq!(broker.kinds(), vec![(0, PromptKindTag::HostKey)]);
    assert_eq!(server.count("auth:"), 0, "{:?}", server.events());
}

#[tokio::test]
async fn changed_host_key_is_refused_before_any_prompt_or_auth() {
    let server = password_server("pw1");
    let (_d, kh) = tmp();
    let other = host_key_of(&ed25519(99));
    KnownHosts::add(&kh, "127.0.0.1", server.port(), &other, false).unwrap();
    let broker = ScriptBroker::new(vec![accept_host(), password("pw1")]);
    let err = connect(cfg(&server, &kh), broker.clone())
        .await
        .unwrap_err();
    match &err {
        Error::HostKeyChanged {
            expected, got, hop, ..
        } => {
            assert_eq!(expected, &other.fingerprint());
            assert_eq!(got, &server.host_key.fingerprint());
            assert!(hop.is_target());
        }
        e => panic!("expected HostKeyChanged, got {e}"),
    }
    assert_eq!(err.category(), "host-key");
    assert!(
        broker.seen().is_empty(),
        "no prompt at all on a changed key"
    );
    assert_eq!(server.count("auth:"), 0, "no auth request on a changed key");
}

/// REG-063 (BUG-001): a known_hosts that exists but can't be read refuses the connection with "could not read
/// known_hosts"; it is never taken as "no hosts known", which would turn a pinned (or changed) host into a first-use
/// question. Nothing is asked and nothing is sent.
#[tokio::test]
async fn unreadable_known_hosts_refuses_instead_of_first_use() {
    let server = password_server("pw1");
    let (d, kh) = tmp();
    // The real file pins a different key (so this host is Changed if it could be read), followed by an unreadable file.
    let other = host_key_of(&ed25519(98));
    KnownHosts::add(&kh, "127.0.0.1", server.port(), &other, false).unwrap();
    let folder = d.path().join("known_hosts2");
    std::fs::create_dir(&folder).unwrap();
    let undecodable = d.path().join("known_hosts3");
    std::fs::write(&undecodable, b"127.0.0.1 \xff\xfe\n").unwrap();
    for bad in [folder, undecodable] {
        let mut c = cfg(&server, &kh);
        c.known_hosts = vec![bad.clone(), kh.clone()];
        let broker = ScriptBroker::new(vec![accept_host(), password("pw1")]);
        let err = connect(c, broker.clone()).await.unwrap_err();
        assert!(matches!(err, Error::KnownHosts { .. }), "{bad:?}: {err}");
        assert!(
            err.to_string().contains("could not read known_hosts"),
            "{err}"
        );
        assert!(broker.seen().is_empty(), "no first-use question: {bad:?}");
        assert_eq!(server.count("auth:"), 0, "{:?}", server.events());
    }
}

#[tokio::test]
async fn revoked_and_cert_authority_hosts_are_refused() {
    let server = password_server("pw1");
    for line in [
        format!("@revoked * {}", server.host_key.to_openssh()),
        format!(
            "@cert-authority [127.0.0.1]:{} {}",
            server.port(),
            host_key_of(&ed25519(50)).to_openssh()
        ),
    ] {
        let (_d, kh) = tmp();
        std::fs::write(&kh, format!("{line}\n")).unwrap();
        let broker = ScriptBroker::new(vec![accept_host(), password("pw1")]);
        let err = connect(cfg(&server, &kh), broker.clone())
            .await
            .unwrap_err();
        assert!(
            matches!(
                err,
                Error::HostKeyRevoked { .. } | Error::HostKeyUnsupported { .. }
            ),
            "{err}"
        );
        assert!(broker.seen().is_empty());
    }
    assert_eq!(server.count("auth:"), 0);
}

// --- SSH-006: @revoked per-path matrix (terminal, SFTP, tunnel, jump, reconnect) --------------------

/// Appends `@revoked [127.0.0.1]:port <host key>` for `server` to `known_hosts`.
fn revoke(kh: &Path, server: &TestServer) {
    use std::io::Write as _;
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(kh)
        .unwrap();
    writeln!(
        f,
        "@revoked [127.0.0.1]:{} {}",
        server.port(),
        server.host_key.to_openssh()
    )
    .unwrap();
}

/// Terminal path: a @revoked host key is refused before any prompt, authentication or shell channel.
#[tokio::test]
async fn revoked_host_key_is_refused_on_terminal_path() {
    let server = password_server("pw1");
    let (_d, kh) = tmp();
    revoke(&kh, &server);
    let broker = ScriptBroker::new(vec![accept_host(), password("pw1")]);
    let err = connect(cfg(&server, &kh), broker.clone())
        .await
        .unwrap_err();
    assert!(matches!(err, Error::HostKeyRevoked { .. }), "{err}");
    assert_eq!(err.category(), "host-key");
    assert!(broker.seen().is_empty(), "no prompt on a revoked key");
    assert_eq!(server.count("auth:"), 0, "{:?}", server.events());
    assert_eq!(server.count("channel:session"), 0, "{:?}", server.events());
    assert_eq!(server.count("shell"), 0);
}

/// SFTP path: a tab refused by @revoked never authenticates and never opens an SFTP subsystem.
#[tokio::test]
async fn revoked_host_key_is_refused_on_sftp_path() {
    let server = TestServer::start(
        11,
        ServerOpts {
            methods: vec![MethodKind::Password],
            password: Some("pw1".into()),
            sftp_server: Some(PathBuf::from("/nonexistent/sftp-server")),
            ..Default::default()
        },
    );
    let (_d, kh) = tmp();
    revoke(&kh, &server);
    let broker = ScriptBroker::new(vec![accept_host(), password("pw1")]);
    let err = connect(cfg(&server, &kh), broker.clone())
        .await
        .unwrap_err();
    assert!(matches!(err, Error::HostKeyRevoked { .. }), "{err}");
    assert!(broker.seen().is_empty());
    assert_eq!(server.count("auth:"), 0, "{:?}", server.events());
    assert_eq!(server.count("channel:session"), 0, "{:?}", server.events());
    assert_eq!(server.count("subsystem:sftp"), 0);
}

/// Tunnel path: the connection that would carry a local forward is refused by @revoked before any
/// `direct-tcpip` channel is opened toward the tunnel destination.
#[tokio::test]
async fn revoked_host_key_is_refused_on_tunnel_path() {
    let dest = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let forward = LocalForward::new("127.0.0.1", dest.local_addr().unwrap().port());
    let server = password_server("pw1");
    let (_d, kh) = tmp();
    revoke(&kh, &server);
    let broker = ScriptBroker::new(vec![accept_host(), password("pw1")]);
    let err = connect(cfg(&server, &kh), broker.clone())
        .await
        .unwrap_err();
    assert!(matches!(err, Error::HostKeyRevoked { .. }), "{err}");
    assert!(broker.seen().is_empty());
    assert_eq!(server.count("auth:"), 0, "{:?}", server.events());
    assert_eq!(
        server.count(&format!("direct-tcpip:127.0.0.1:{}", forward.remote_port)),
        0,
        "no forward channel on a revoked host: {:?}",
        server.events()
    );
}

/// Jump path: a @revoked jump host is refused with its own hop label before it authenticates or reaches the target.
#[tokio::test]
async fn revoked_jump_host_key_is_refused_before_any_authentication() {
    let jump = TestServer::start(
        13,
        ServerOpts {
            methods: vec![MethodKind::Password],
            password: Some("jump-pw".into()),
            ..Default::default()
        },
    );
    let target = password_server("target-pw");
    let (_d, kh) = tmp();
    revoke(&kh, &jump);
    let mut c = cfg(&target, &kh);
    c.jumps = vec![HopConfig::new("127.0.0.1", jump.port(), "outer")];
    let broker = ScriptBroker::new(vec![
        password("jump-pw"),
        accept_host(),
        password("target-pw"),
    ]);
    let err = connect(c, broker.clone()).await.unwrap_err();
    match &err {
        Error::HostKeyRevoked { hop, fingerprint } => {
            assert_eq!(hop.index, 0, "the jump hop is named");
            assert!(!hop.is_target());
            assert_eq!(fingerprint, &jump.host_key.fingerprint());
        }
        e => panic!("expected HostKeyRevoked on the jump hop, got {e}"),
    }
    assert!(broker.seen().is_empty(), "no prompt: {:?}", broker.kinds());
    assert_eq!(jump.count("auth:"), 0, "{:?}", jump.events());
    assert_eq!(jump.count("direct-tcpip:"), 0);
    assert_eq!(target.count("auth:"), 0);
    assert_eq!(target.count("channel:session"), 0);
}

/// Jump path: a trusted jump host carries the hop, then a @revoked target key is refused at the target hop, with no
/// prompt and no sign-in to the target.
#[tokio::test]
async fn revoked_target_key_behind_a_trusted_jump_is_refused() {
    let target = password_server("target-pw");
    let jump = TestServer::start(
        14,
        ServerOpts {
            methods: vec![MethodKind::Password],
            password: Some("jump-pw".into()),
            ..Default::default()
        },
    );
    let (_d, kh) = tmp();
    trust(&kh, &jump);
    revoke(&kh, &target);
    let mut c = cfg(&target, &kh);
    c.jumps = vec![HopConfig::new("127.0.0.1", jump.port(), "outer")];
    let broker = ScriptBroker::new(vec![
        password("jump-pw"),
        accept_host(),
        password("target-pw"),
    ]);
    let err = connect(c, broker.clone()).await.unwrap_err();
    match &err {
        Error::HostKeyRevoked { hop, fingerprint } => {
            assert_eq!(hop.index, 1, "the target hop is named");
            assert!(hop.is_target());
            assert_eq!(fingerprint, &target.host_key.fingerprint());
        }
        e => panic!("expected HostKeyRevoked on the target hop, got {e}"),
    }
    assert_eq!(
        broker.kinds(),
        vec![(0, PromptKindTag::Password)],
        "only the jump hop signs in; the target asks nothing"
    );
    assert_eq!(jump.count("auth:password:outer:ok"), 1);
    assert_eq!(target.count("auth:"), 0, "{:?}", target.events());
    assert_eq!(target.count("channel:session"), 0);
}

/// Jump path: a jump host presenting a certificate whose certified key is @revoked is refused at the jump hop.
#[tokio::test]
async fn revoked_certified_jump_key_is_refused() {
    let ca = ed25519(67);
    let jump = cert_server(&ca, CA_PRINCIPAL);
    let target = password_server("target-pw");
    let (_d, kh) = tmp();
    std::fs::write(
        &kh,
        format!(
            "@revoked [127.0.0.1]:{} {}\n@cert-authority [127.0.0.1]:{} {}\n",
            jump.port(),
            jump.host_key.to_openssh(),
            jump.port(),
            ca.public_key().to_openssh().unwrap()
        ),
    )
    .unwrap();
    let mut c = cfg(&target, &kh);
    c.jumps = vec![HopConfig::new("127.0.0.1", jump.port(), "outer")];
    let broker = ScriptBroker::new(vec![password("pw1"), accept_host(), password("target-pw")]);
    let err = connect(c, broker.clone()).await.unwrap_err();
    match &err {
        Error::HostKeyRevoked { hop, fingerprint } => {
            assert_eq!(hop.index, 0);
            assert!(!hop.is_target());
            assert_eq!(fingerprint, &jump.host_key.fingerprint());
        }
        e => panic!("expected HostKeyRevoked on the certified jump hop, got {e}"),
    }
    assert!(broker.seen().is_empty(), "no prompt: {:?}", broker.kinds());
    assert_eq!(jump.count("auth:"), 0, "{:?}", jump.events());
    assert_eq!(target.count("auth:"), 0);
}

/// Reconnect path: a key was trusted on the first connection; when known_hosts later marks it @revoked, the next
/// connection (a reconnect to the same target) refuses it before any prompt or sign-in.
#[tokio::test]
async fn revoked_host_key_is_refused_on_reconnect() {
    let server = password_server("pw1");
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let broker = ScriptBroker::new(vec![password("pw1")]);
    let conn = connect(cfg(&server, &kh), broker).await.unwrap();
    assert_eq!(server.count("auth:password:tester:ok"), 1);
    drop(conn);

    revoke(&kh, &server);
    let broker = ScriptBroker::new(vec![accept_host(), password("pw1")]);
    let err = connect(cfg(&server, &kh), broker.clone())
        .await
        .unwrap_err();
    assert!(matches!(err, Error::HostKeyRevoked { .. }), "{err}");
    assert!(broker.seen().is_empty(), "no prompt on reconnect");
    assert_eq!(
        server.count("auth:password:tester:ok"),
        1,
        "no second sign-in after the key was revoked"
    );
    assert_eq!(server.count("channel:session"), 0);
}

// --- SSH-006: host certificates from @cert-authority ---------------------------------------------

/// A server that presents a host certificate for its own host key, signed by `ca` and listing `principal`.
fn cert_server(ca: &PrivateKey, principal: &str) -> TestServer {
    TestServer::start(
        1,
        ServerOpts {
            methods: vec![MethodKind::Password],
            password: Some("pw1".into()),
            host_cert_ca: Some((ca.clone(), vec![principal.to_string()])),
            ..Default::default()
        },
    )
}

/// Like [`cert_server`] but with a host certificate that is already expired.
fn cert_server_expired(ca: &PrivateKey, principal: &str) -> TestServer {
    TestServer::start(
        1,
        ServerOpts {
            methods: vec![MethodKind::Password],
            password: Some("pw1".into()),
            host_cert_ca: Some((ca.clone(), vec![principal.to_string()])),
            host_cert_expired: true,
            ..Default::default()
        },
    )
}

/// A CA that signs a host certificate for the test host (127.0.0.1).
const CA_PRINCIPAL: &str = "127.0.0.1";

/// Writes `@cert-authority [127.0.0.1]:port <CA>` so the client trusts `ca` for the host.
fn trust_ca(known_hosts: &Path, server: &TestServer, ca: &PrivateKey) {
    let line = format!(
        "@cert-authority [127.0.0.1]:{} {}\n",
        server.port(),
        ca.public_key().to_openssh().unwrap()
    );
    std::fs::write(known_hosts, line).unwrap();
}

/// A trusted CA and a server presenting a host certificate signed by it: the connection is accepted with no
/// first-use card at all (the host-key prompt must not appear).
#[tokio::test]
async fn host_certificate_from_trusted_ca_is_accepted_without_a_card() {
    let ca = ed25519(60);
    let server = cert_server(&ca, CA_PRINCIPAL);
    let (_d, kh) = tmp();
    trust_ca(&kh, &server, &ca);
    // The broker would refuse any host-key prompt, so a first-use card would fail the test.
    let broker = ScriptBroker::new(vec![password("pw1")]);
    let conn = connect(cfg(&server, &kh), broker.clone())
        .await
        .expect("trusted host certificate must authenticate");
    assert_eq!(
        broker.seen().len(),
        1,
        "no host-key prompt: {:?}",
        broker.seen()
    );
    assert!(matches!(broker.seen()[0].kind, PromptKind::Password));
    assert_eq!(conn.hops()[0].host_key_status, HostKeyStatus::Known);
    drop(conn);
}

/// A certificate signed by an untrusted CA is refused, not silently trusted.
#[tokio::test]
async fn host_certificate_from_untrusted_ca_is_refused() {
    let trusted = ed25519(61);
    let evil_ca = ed25519(62);
    // Server's cert is signed by evil_ca, but known_hosts trusts `trusted` only.
    let server = cert_server(&evil_ca, CA_PRINCIPAL);
    let (_d, kh) = tmp();
    trust_ca(&kh, &server, &trusted);
    let broker = ScriptBroker::new(vec![password("pw1")]);
    let err = connect(cfg(&server, &kh), broker).await.unwrap_err();
    assert!(
        matches!(err, Error::HostKeyCertUntrusted { .. }),
        "got {err}"
    );
}

/// A certificate that is outside its validity period is refused as expired.
#[tokio::test]
async fn expired_host_certificate_is_refused() {
    let ca = ed25519(63);
    let server = cert_server_expired(&ca, CA_PRINCIPAL);
    let (_d, kh) = tmp();
    trust_ca(&kh, &server, &ca);
    let broker = ScriptBroker::new(vec![password("pw1")]);
    let err = connect(cfg(&server, &kh), broker).await.unwrap_err();
    assert!(matches!(err, Error::HostKeyCertExpired { .. }), "got {err}");
}

/// A certificate that does not list the connection host among its principals is refused.
#[tokio::test]
async fn host_certificate_with_wrong_principal_is_refused() {
    let ca = ed25519(64);
    // Principal is a different host than the one the client connects to (127.0.0.1).
    let server = cert_server(&ca, "wrong.example.com");
    let (_d, kh) = tmp();
    trust_ca(&kh, &server, &ca);
    let broker = ScriptBroker::new(vec![password("pw1")]);
    let err = connect(cfg(&server, &kh), broker).await.unwrap_err();
    assert!(
        matches!(err, Error::HostKeyCertWrongPrincipal { .. }),
        "got {err}"
    );
}

/// A host certificate whose certified key is listed under `@revoked` is refused (REVOKED applies to the key, not
/// the certificate blob).
#[tokio::test]
async fn revoked_certified_key_refuses_host_certificate() {
    let ca = ed25519(65);
    let server = cert_server(&ca, CA_PRINCIPAL);
    let (_d, kh) = tmp();
    // Revoke the server's host key (the certified key inside the certificate) AND trust the CA, so the only
    // remaining path is the revocation check.
    std::fs::write(
        &kh,
        format!(
            "@revoked [127.0.0.1]:{} {}\n@cert-authority [127.0.0.1]:{} {}\n",
            server.port(),
            server.host_key.to_openssh(),
            server.port(),
            ca.public_key().to_openssh().unwrap()
        ),
    )
    .unwrap();
    let broker = ScriptBroker::new(vec![password("pw1")]);
    let err = connect(cfg(&server, &kh), broker).await.unwrap_err();
    assert!(matches!(err, Error::HostKeyRevoked { .. }), "got {err}");
}

/// A server presenting a plain key while known_hosts only has @cert-authority entries is still refused (a plain
/// key cannot be checked against a CA) — this is the existing SSH-006 boundary for plain keys.
#[tokio::test]
async fn plain_key_with_only_cert_authority_is_refused() {
    let ca = ed25519(66);
    let server = password_server("pw1");
    let (_d, kh) = tmp();
    trust_ca(&kh, &server, &ca);
    let broker = ScriptBroker::new(vec![accept_host(), password("pw1")]);
    let err = connect(cfg(&server, &kh), broker.clone())
        .await
        .unwrap_err();
    assert!(matches!(err, Error::HostKeyUnsupported { .. }), "got {err}");
    assert!(broker.seen().is_empty());
}

// --- SSH-006: user certificates ----------------------------------------------------------------

/// A user certificate signed by the trusted CA, valid for the login user and inside its validity window,
/// authenticates; the broker is never asked for a password.
#[tokio::test]
async fn user_certificate_signed_by_ca_authenticates() {
    let ca = ed25519(70);
    let user_key = ed25519(71);
    let server = TestServer::start(
        7,
        ServerOpts {
            methods: vec![MethodKind::PublicKey],
            accepted_key: Some(user_key.public_key().clone()),
            ..Default::default()
        },
    );
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let key_path = write_key(_d.path(), "id_test", &user_key);
    write_cert(
        _d.path(),
        "id_test-cert.pub",
        &make_user_cert(&user_key, &ca, USER),
    );
    let mut c = cfg(&server, &kh);
    c.target = c.target.with_identity_file(&key_path);
    let broker = ScriptBroker::new(vec![password("never_used")]);
    connect(c, broker.clone())
        .await
        .expect("trusted user certificate authenticates");
    assert!(broker.seen().is_empty(), "no password prompt asked");
    assert_eq!(
        server.count("auth:publickey:tester:ok"),
        1,
        "certified key accepted"
    );
}

/// An expired user certificate fails before being offered, with a specific error.
#[tokio::test]
async fn expired_user_certificate_fails_with_specific_error() {
    let ca = ed25519(72);
    let user_key = ed25519(73);
    let expired = {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let mut b = russh::keys::ssh_key::certificate::Builder::new_with_random_nonce(
            &mut rand_010::rng(),
            user_key.public_key().clone(),
            now - 7200,
            now - 3600,
        )
        .unwrap();
        b.key_id("expired").unwrap();
        b.cert_type(russh::keys::ssh_key::certificate::CertType::User)
            .unwrap();
        b.valid_principal(USER).unwrap();
        b.sign(&ca).unwrap()
    };
    let server = TestServer::start(
        8,
        ServerOpts {
            methods: vec![MethodKind::PublicKey],
            accepted_key: Some(user_key.public_key().clone()),
            ..Default::default()
        },
    );
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let key_path = write_key(_d.path(), "id_test", &user_key);
    write_cert(_d.path(), "id_test-cert.pub", &expired);
    let mut c = cfg(&server, &kh);
    c.target = c.target.with_identity_file(&key_path);
    let broker = ScriptBroker::new(vec![password("pw")]);
    let err = connect(c, broker).await.unwrap_err();
    assert!(
        matches!(err, Error::UserCertExpired { .. }),
        "expired user cert should give a specific error: {err}"
    );
}

/// A user certificate whose principals do not include the login user fails before being offered,
/// with a specific error.
#[tokio::test]
async fn user_certificate_wrong_principal_fails_with_specific_error() {
    let ca = ed25519(74);
    let user_key = ed25519(75);
    let server = TestServer::start(
        9,
        ServerOpts {
            methods: vec![MethodKind::PublicKey],
            accepted_key: Some(user_key.public_key().clone()),
            ..Default::default()
        },
    );
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let key_path = write_key(_d.path(), "id_test", &user_key);
    write_cert(
        _d.path(),
        "id_test-cert.pub",
        &make_user_cert(&user_key, &ca, "otheruser"),
    );
    let mut c = cfg(&server, &kh);
    c.target = c.target.with_identity_file(&key_path);
    let broker = ScriptBroker::new(vec![password("pw")]);
    let err = connect(c, broker).await.unwrap_err();
    assert!(
        matches!(
            err,
            Error::UserCertWrongPrincipal { ref user, .. } if user == USER
        ),
        "wrong-principal user cert should give a specific error: {err}"
    );
}

#[tokio::test]
async fn wrong_password_is_never_retried_by_default() {
    let server = password_server("right");
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let broker = ScriptBroker::new(vec![password("wrong"), password("right")]);
    let err = connect(cfg(&server, &kh), broker.clone())
        .await
        .unwrap_err();
    assert!(matches!(err, Error::AuthFailed { .. }), "{err}");
    assert_eq!(broker.kinds(), vec![(0, PromptKindTag::Password)]);
    assert_eq!(server.count("auth:password"), 1, "{:?}", server.events());
}

#[tokio::test]
async fn retry_only_when_broker_opts_in_and_bounded() {
    let server = password_server("right");
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let broker = ScriptBroker::with_retry(vec![password("wrong"), password("right")]);
    connect(cfg(&server, &kh), broker.clone()).await.unwrap();
    let attempts: Vec<u32> = broker.seen().iter().map(|p| p.attempt).collect();
    assert_eq!(attempts, vec![1, 2]);
    assert_eq!(server.count("auth:password"), 2);

    // Even an always-retry broker gets at most MAX_ATTEMPTS prompts.
    let broker = ScriptBroker::with_retry(vec![
        password("a"),
        password("b"),
        password("c"),
        password("d"),
    ]);
    let _ = connect(cfg(&server, &kh), broker.clone())
        .await
        .unwrap_err();
    assert_eq!(broker.seen().len(), myterm_ssh::MAX_ATTEMPTS as usize);
}

#[tokio::test]
async fn cancel_at_password_aborts_with_nothing_sent() {
    let server = password_server("pw");
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let broker = ScriptBroker::new(vec![]); // answers Cancel
    let err = connect(cfg(&server, &kh), broker.clone())
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Cancelled { .. }), "{err}");
    assert_eq!(server.count("auth:password"), 0);
}

#[tokio::test]
async fn keyboard_interactive_rounds_are_unverified_and_one_attempt() {
    let server = TestServer::start(
        2,
        ServerOpts {
            methods: vec![MethodKind::KeyboardInteractive],
            kbd_rounds: vec![
                ("Verification code: ".into(), "123456".into()),
                ("Password: ".into(), "kbd-pw".into()),
            ],
            ..Default::default()
        },
    );
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let r = |s: &str| {
        (
            PromptKindTag::KeyboardInteractive,
            Answer::Responses(vec![Secret::new(s)]),
        )
    };
    let broker = ScriptBroker::new(vec![r("123456"), r("kbd-pw")]);
    connect(cfg(&server, &kh), broker.clone()).await.unwrap();
    let seen = broker.seen();
    assert_eq!(seen.len(), 2);
    for (p, expected) in seen.iter().zip(["Verification code: ", "Password: "]) {
        match &p.kind {
            PromptKind::KeyboardInteractive { prompts, name, .. } => {
                assert_eq!(prompts.len(), 1);
                assert_eq!(prompts[0].text.as_str(), expected);
                assert!(!prompts[0].echo);
                assert_eq!(name.as_str(), "test-kbd");
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(p.attempt, 1, "rounds of one attempt are not retries");
    }
}

#[tokio::test]
async fn auth_order_key_file_before_password_and_only_offered_methods() {
    let client_key = ed25519(10);
    let server = TestServer::start(
        3,
        ServerOpts {
            methods: vec![MethodKind::PublicKey, MethodKind::Password],
            password: Some("pw".into()),
            accepted_key: Some(client_key.public_key().clone()),
            ..Default::default()
        },
    );
    let (d, kh) = tmp();
    trust(&kh, &server);
    let key_path = write_key(d.path(), "id_test", &client_key);
    let mut c = cfg(&server, &kh);
    c.target = c
        .target
        .with_identity_file(d.path().join("missing_key"))
        .with_identity_file(&key_path);
    let broker = ScriptBroker::new(vec![password("pw")]);
    connect(c, broker.clone()).await.unwrap();
    assert!(
        broker.seen().is_empty(),
        "key auth succeeded; password never asked"
    );
    assert_eq!(server.count("auth:publickey:tester:ok"), 1);
    assert_eq!(server.count("auth:password"), 0);

    // A password-only server is never offered the key, and a disabled method is never asked.
    let pw_server = password_server("pw");
    trust(&kh, &pw_server);
    let mut c = cfg(&pw_server, &kh);
    c.target = c
        .target
        .with_identity_file(&key_path)
        .with_methods(AuthMethods {
            password: false,
            ..AuthMethods::default()
        });
    let broker = ScriptBroker::new(vec![password("pw")]);
    let err = connect(c, broker.clone()).await.unwrap_err();
    assert!(matches!(err, Error::AuthFailed { .. }), "{err}");
    assert!(broker.seen().is_empty());
    assert_eq!(pw_server.count("auth:publickey"), 0);
}

fn key_and_password_server(seed: u8) -> TestServer {
    TestServer::start(
        seed,
        ServerOpts {
            methods: vec![MethodKind::PublicKey, MethodKind::Password],
            password: Some("pw".into()),
            accepted_key: Some(ed25519(99).public_key().clone()),
            ..Default::default()
        },
    )
}

fn key_file_notices(broker: &ScriptBroker) -> Vec<(String, KeyFileProblem)> {
    broker
        .notices()
        .into_iter()
        .filter_map(|(_, n)| match n {
            Notice::KeyFileUnavailable { name, problem } => Some((name, problem)),
            _ => None,
        })
        .collect()
}

/// BUG-056: a configured key file that is missing or unreadable is reported (notice before the password prompt, and
/// in the attempted-methods list), by file name only.
#[tokio::test]
async fn missing_configured_key_file_is_reported_before_the_password() {
    let server = key_and_password_server(4);
    let (d, kh) = tmp();
    trust(&kh, &server);
    let missing = d.path().join("mxqa_ed25519");
    let unreadable = d.path().join("a_folder_key");
    std::fs::create_dir(&unreadable).unwrap();
    let mut c = cfg(&server, &kh);
    c.target = c
        .target
        .with_identity_file(&missing)
        .with_identity_file(&unreadable);
    let broker = ScriptBroker::new(vec![password("pw")]);
    connect(c, broker.clone()).await.unwrap();
    assert_eq!(
        key_file_notices(&broker),
        vec![
            ("mxqa_ed25519".to_string(), KeyFileProblem::NotFound),
            ("a_folder_key".to_string(), KeyFileProblem::Unreadable),
        ]
    );
    for (_, n) in broker.notices() {
        let text = format!("{n:?}");
        assert!(
            !text.contains(&*d.path().to_string_lossy()),
            "no full path in notices: {text}"
        );
    }
    assert_eq!(broker.kinds(), vec![(0, PromptKindTag::Password)]);

    // Nothing else to try: the failure lists the key and why.
    let mut c = cfg(&server, &kh);
    c.target = c
        .target
        .with_identity_file(&missing)
        .with_methods(AuthMethods {
            password: false,
            keyboard_interactive: false,
            ..AuthMethods::default()
        });
    match connect(c, ScriptBroker::new(vec![])).await.unwrap_err() {
        Error::AuthFailed { tried, .. } => {
            assert!(
                tried.contains("key mxqa_ed25519 (file not found)"),
                "{tried}"
            );
        }
        other => panic!("{other}"),
    }
}

/// BUG-056: OpenSSH's default identities stay silent when missing, and one configured explicitly is not offered twice.
#[tokio::test]
async fn missing_default_identity_stays_silent() {
    let server = key_and_password_server(5);
    let (d, kh) = tmp();
    trust(&kh, &server);
    let mut c = cfg(&server, &kh);
    c.target.default_identity_files = vec![d.path().join("id_ed25519"), d.path().join("id_rsa")];
    let broker = ScriptBroker::new(vec![password("pw")]);
    connect(c, broker.clone()).await.unwrap();
    assert!(
        key_file_notices(&broker).is_empty(),
        "{:?}",
        broker.notices()
    );
    assert_eq!(broker.kinds(), vec![(0, PromptKindTag::Password)]);

    let mut c = cfg(&server, &kh);
    c.target.default_identity_files = vec![d.path().join("id_ed25519")];
    c.target = c
        .target
        .with_identity_file(d.path().join("id_ed25519"))
        .with_methods(AuthMethods {
            password: false,
            keyboard_interactive: false,
            ..AuthMethods::default()
        });
    let broker = ScriptBroker::new(vec![]);
    match connect(c, broker.clone()).await.unwrap_err() {
        Error::AuthFailed { tried, .. } => {
            assert_eq!(tried, "key id_ed25519 (file not found)", "reported once");
        }
        other => panic!("{other}"),
    }
    assert_eq!(key_file_notices(&broker).len(), 1);
}

#[tokio::test]
async fn encrypted_key_passphrase_comes_from_broker_once() {
    // Uses the system ssh-keygen to make an encrypted key (no key material in the repo). Skips if unavailable.
    let (d, kh) = tmp();
    let key_path = d.path().join("id_enc");
    let ok = std::process::Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "correct horse", "-C", "", "-f"])
        .arg(&key_path)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        eprintln!("SKIP: ssh-keygen not available");
        return;
    }
    let pubkey = russh::keys::load_public_key(key_path.with_extension("pub")).unwrap();
    let server = TestServer::start(
        4,
        ServerOpts {
            methods: vec![MethodKind::PublicKey],
            accepted_key: Some(pubkey.clone()),
            ..Default::default()
        },
    );
    trust(&kh, &server);
    let pass = |s: &str| (PromptKindTag::KeyPassphrase, Answer::Secret(Secret::new(s)));

    let mut c = cfg(&server, &kh);
    c.target = c.target.with_identity_file(&key_path);
    let broker = ScriptBroker::new(vec![pass("correct horse")]);
    connect(c.clone(), broker.clone()).await.unwrap();
    let seen = broker.seen();
    assert_eq!(seen.len(), 1);
    match &seen[0].kind {
        PromptKind::KeyPassphrase { path, fingerprint } => {
            assert_eq!(path, &key_path);
            assert_eq!(
                fingerprint.as_deref(),
                Some(
                    pubkey
                        .fingerprint(russh::keys::HashAlg::Sha256)
                        .to_string()
                        .as_str()
                )
            );
        }
        other => panic!("{other:?}"),
    }

    let broker = ScriptBroker::new(vec![pass("wrong"), pass("correct horse")]);
    let err = connect(c, broker.clone()).await.unwrap_err();
    assert!(matches!(err, Error::WrongPassphrase { .. }), "{err}");
    assert_eq!(
        broker.seen().len(),
        1,
        "wrong passphrase not retried without opt-in"
    );
}

#[tokio::test]
async fn jump_chain_verifies_and_labels_every_hop() {
    let target_key = ed25519(20);
    let target = TestServer::start(
        5,
        ServerOpts {
            methods: vec![MethodKind::PublicKey, MethodKind::Password],
            password: Some("target-pw".into()),
            accepted_key: Some(target_key.public_key().clone()),
            ..Default::default()
        },
    );
    let jump = TestServer::start(
        6,
        ServerOpts {
            methods: vec![MethodKind::Password],
            password: Some("jump-pw".into()),
            ..Default::default()
        },
    );
    let (d, kh) = tmp();
    // Only the jump host is known; the target's key is unknown and must be asked for, labelled as the target.
    trust(&kh, &jump);
    let key_path = write_key(d.path(), "id_target", &target_key);
    let mut c = ConnectConfig::new(
        HopConfig::new("127.0.0.1", target.port(), "inner").with_identity_file(&key_path),
        vec![kh.clone()],
    )
    .with_jump(HopConfig::new("127.0.0.1", jump.port(), "outer"));
    c.agent = AgentSource::Disabled;
    c.timeout = Duration::from_secs(5);

    let broker = ScriptBroker::new(vec![password("jump-pw"), accept_host()]);
    let conn = connect(c.clone(), broker.clone()).await.unwrap();
    assert_eq!(
        broker.kinds(),
        vec![(0, PromptKindTag::Password), (1, PromptKindTag::HostKey)]
    );
    let seen = broker.seen();
    assert!(!seen[0].hop.is_target());
    assert_eq!(seen[0].hop.user, "outer");
    assert!(seen[1].hop.is_target());
    assert_eq!(conn.hops().len(), 2);
    assert_eq!(conn.hops()[0].host_key_status, HostKeyStatus::Known);
    assert_eq!(conn.hops()[1].host_key, target.host_key);
    // The jump host carried the hop; the target never saw the jump password.
    assert_eq!(
        jump.count(&format!("direct-tcpip:127.0.0.1:{}", target.port())),
        1
    );
    assert_eq!(target.count("auth:password"), 0);
    assert_eq!(jump.count("auth:password:outer:ok"), 1);

    let out = conn.exec_output(&["hostname"], 1 << 16).await.unwrap();
    assert_eq!(out.stdout, b"ran: hostname\n");
    assert_eq!(target.count("exec:hostname"), 1);
    assert_eq!(jump.count("exec:"), 0);
    drop(conn);

    // A changed target key behind a good jump host: refused, labelled with the target hop.
    let (_d2, kh2) = tmp();
    trust(&kh2, &jump);
    KnownHosts::add(
        &kh2,
        "127.0.0.1",
        target.port(),
        &host_key_of(&ed25519(77)),
        false,
    )
    .unwrap();
    c.known_hosts = vec![kh2];
    let broker = ScriptBroker::new(vec![password("jump-pw"), accept_host()]);
    match connect(c, broker.clone()).await.unwrap_err() {
        Error::HostKeyChanged { hop, .. } => assert_eq!(hop.index, 1),
        e => panic!("{e}"),
    }
    assert_eq!(broker.kinds(), vec![(0, PromptKindTag::Password)]);
}

async fn key_server(seed: u8) -> (TestServer, ConnectConfig, tempfile::TempDir) {
    let client_key = ed25519(seed + 100);
    let server = TestServer::start(
        seed,
        ServerOpts {
            methods: vec![MethodKind::PublicKey],
            accepted_key: Some(client_key.public_key().clone()),
            banner: Some("Authorized use only\n".into()),
            ..Default::default()
        },
    );
    let (d, kh) = tmp();
    trust(&kh, &server);
    let key_path = write_key(d.path(), "id", &client_key);
    let mut c = cfg(&server, &kh);
    c.target = c.target.with_identity_file(key_path);
    (server, c, d)
}

#[tokio::test]
async fn shell_echo_resize_exec_and_missing_sftp() {
    let (server, c, _d) = key_server(7).await;
    let conn = connect(c, ScriptBroker::new(vec![])).await.unwrap();
    assert_eq!(
        conn.hops()[0].banner.as_ref().map(|b| b.as_str()),
        Some("Authorized use only\n")
    );

    let mut shell = conn
        .open_shell(Pty::new("xterm-256color", 120, 40))
        .await
        .unwrap();
    shell.write(b"hello\n").await.unwrap();
    let mut got = Vec::new();
    while got.len() < 6 {
        match tokio::time::timeout(Duration::from_secs(5), shell.recv())
            .await
            .unwrap()
        {
            Some(ChannelEvent::Data(d)) => got.extend_from_slice(&d),
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(got, b"hello\n");
    shell.resize(100, 30).await.unwrap();
    // Resize is fire-and-forget; give the server a moment.
    for _ in 0..50 {
        if server.count("resize:100x30") == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(server.count("pty:xterm-256color:120x40"), 1);
    assert_eq!(server.count("resize:100x30"), 1);

    let out = conn
        .exec_output(&["printf", "%s", "a b; $(id)"], 1 << 16)
        .await
        .unwrap();
    assert_eq!(out.stdout, b"ran: printf %s 'a b; $(id)'\n".to_vec());
    assert_eq!(out.stderr, b"err\n");
    assert_eq!(out.exit_status, Some(7));
    assert!(!out.truncated);
    let small = conn.exec_output(&["x"], 4).await.unwrap();
    assert!(small.truncated);

    let t = std::time::Instant::now();
    let err = match conn.open_sftp().await {
        Ok(_) => panic!("SFTP unexpectedly opened"),
        Err(e) => e,
    };
    assert!(matches!(err, Error::SftpUnavailable(_)), "{err}");
    assert!(
        t.elapsed() < Duration::from_secs(2),
        "no hang on a missing subsystem"
    );
    // The shell still works after the SFTP failure (REG-017).
    shell.write(b"x").await.unwrap();
    assert!(matches!(
        tokio::time::timeout(Duration::from_secs(5), shell.recv())
            .await
            .unwrap(),
        Some(ChannelEvent::Data(_))
    ));
}

/// TERM-016 acceptance 1: Break on a shell sends the SSH "break" channel request (RFC 4254 6.5), with its length in
/// milliseconds, and the fixture server sees it.
#[tokio::test]
async fn shell_break_sends_the_ssh_break_channel_request() {
    let (server, c, _d) = key_server(8).await;
    let conn = connect(c, ScriptBroker::new(vec![])).await.unwrap();
    let shell = conn
        .open_shell(Pty::new("xterm-256color", 80, 24))
        .await
        .unwrap();
    assert_eq!(server.count("break:"), 0);
    shell.break_(250).await.unwrap();
    for _ in 0..100 {
        if server.count("break:250") == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(server.count("break:250"), 1, "{:?}", server.events());
}

/// SSH signals reach the server as an RFC 4254 section 6.9 "signal" channel request, by signal name.
#[tokio::test]
async fn shell_signal_reaches_the_server() {
    let (server, c, _d) = key_server(8).await;
    let conn = connect(c, ScriptBroker::new(vec![])).await.unwrap();
    let shell = conn
        .open_shell(Pty::new("xterm-256color", 80, 24))
        .await
        .unwrap();
    shell.signal(myterm_ssh::Signal::Int).await.unwrap();
    shell.signal(myterm_ssh::Signal::Term).await.unwrap();
    for _ in 0..100 {
        if server.count("signal:INT") == 1 && server.count("signal:TERM") == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(server.count("signal:INT"), 1, "{:?}", server.events());
    assert_eq!(server.count("signal:TERM"), 1, "{:?}", server.events());
}

async fn echo_server() -> (std::net::SocketAddr, tokio::task::JoinHandle<()>) {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    let task = tokio::spawn(async move {
        while let Ok((mut s, _)) = l.accept().await {
            tokio::spawn(async move {
                let mut buf = [0u8; 1024];
                while let Ok(n) = s.read(&mut buf).await {
                    if n == 0 || s.write_all(&buf[..n]).await.is_err() {
                        break;
                    }
                }
            });
        }
    });
    (addr, task)
}

#[tokio::test]
async fn local_forward_is_loopback_and_stops_on_drop() {
    let (_server, c, _d) = key_server(8).await;
    let (echo, echo_task) = echo_server().await;
    let conn = connect(c, ScriptBroker::new(vec![])).await.unwrap();

    let mut bad = LocalForward::new("127.0.0.1", echo.port());
    bad.bind = "0.0.0.0:0".parse().unwrap();
    assert!(matches!(
        conn.forward_local(bad).await,
        Err(Error::Forward(_))
    ));

    let fwd = conn
        .forward_local(LocalForward::new("127.0.0.1", echo.port()))
        .await
        .unwrap();
    let addr = fwd.local_addr();
    assert!(addr.ip().is_loopback());
    for msg in [&b"ping"[..], b"second connection"] {
        let mut s = tokio::net::TcpStream::connect(addr).await.unwrap();
        s.write_all(msg).await.unwrap();
        let mut buf = vec![0u8; msg.len()];
        tokio::time::timeout(Duration::from_secs(5), s.read_exact(&mut buf))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(buf, msg);
    }
    drop(fwd);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(
        tokio::net::TcpStream::connect(addr).await.is_err(),
        "listener closed when the handle was dropped"
    );
    echo_task.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dropping_connection_leaves_no_tasks_or_listeners() {
    let (server, c, _d) = key_server(9).await;
    let (echo, echo_task) = echo_server().await;
    let metrics = tokio::runtime::Handle::current().metrics();
    let baseline = metrics.num_alive_tasks();

    let conn = connect(c, ScriptBroker::new(vec![])).await.unwrap();
    let mut shell = conn.open_shell(Pty::new("xterm", 80, 24)).await.unwrap();
    let fwd = conn
        .forward_local(LocalForward::new("127.0.0.1", echo.port()))
        .await
        .unwrap();
    let addr = fwd.local_addr();
    let mut s = tokio::net::TcpStream::connect(addr).await.unwrap();
    s.write_all(b"x").await.unwrap();
    let mut b = [0u8; 1];
    s.read_exact(&mut b).await.unwrap();
    assert!(metrics.num_alive_tasks() > baseline);

    // Drop the connection while the shell, the forward and a forwarded TCP connection are all alive.
    drop(conn);
    let mut alive = usize::MAX;
    for _ in 0..250 {
        alive = metrics.num_alive_tasks();
        if alive <= baseline {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(
        alive <= baseline,
        "leaked tasks: {alive} alive, baseline {baseline}"
    );
    // The shell sees its channel end; the forwarded socket is closed; the listener is gone.
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                if shell.recv().await.is_none() {
                    break;
                }
            }
        })
        .await,
        Ok(())
    );
    let n = tokio::time::timeout(Duration::from_secs(5), s.read(&mut b))
        .await
        .unwrap();
    assert!(matches!(n, Ok(0) | Err(_)));
    drop(fwd);
    assert!(tokio::net::TcpStream::connect(addr).await.is_err());
    drop(server);
    echo_task.abort();
}

#[tokio::test]
async fn explicit_disconnect_closes_transport() {
    let (_server, c, _d) = key_server(11).await;
    let conn = connect(c, ScriptBroker::new(vec![])).await.unwrap();
    let mut shell = conn.open_shell(Pty::new("xterm", 80, 24)).await.unwrap();
    conn.disconnect().await;
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(5), async {
            while shell.recv().await.is_some() {}
        })
        .await,
        Ok(())
    );
}

#[tokio::test]
async fn tcp_connect_failure_is_a_network_error() {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    drop(l);
    let (_d, kh) = tmp();
    let mut c = ConnectConfig::new(HopConfig::new("127.0.0.1", port, USER), vec![kh]);
    c.agent = AgentSource::Disabled;
    let err = connect(c, ScriptBroker::new(vec![])).await.unwrap_err();
    assert_eq!(err.category(), "network", "{err}");
}

#[tokio::test]
async fn config_without_known_hosts_is_rejected() {
    let c = ConnectConfig::new(HopConfig::new("127.0.0.1", 22, USER), vec![]);
    assert!(matches!(
        connect(c, ScriptBroker::new(vec![])).await,
        Err(Error::Config(_))
    ));
}

/// Public interop 2026-11-28: with an AEAD cipher the reported MAC is `<implicit>` (the engine used to name the unused
/// negotiated HMAC); with a cipher that needs a MAC, the MAC in use is named.
#[tokio::test]
async fn negotiated_names_report_the_mac_actually_in_use() {
    let server = password_server("pw");
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let conn = connect(cfg(&server, &kh), ScriptBroker::new(vec![password("pw")]))
        .await
        .unwrap();
    let n = conn.hops()[0].negotiated.clone().expect("negotiated names");
    assert_eq!(n.cipher, "chacha20-poly1305@openssh.com");
    assert_eq!(n.mac, myterm_ssh::IMPLICIT_MAC);
    assert_eq!(n.host_key, "ssh-ed25519");
    drop(conn);

    let ctr_only = TestServer::start(
        2,
        ServerOpts {
            methods: vec![MethodKind::Password],
            password: Some("pw".into()),
            ciphers: Some(vec![russh::cipher::AES_256_CTR]),
            ..Default::default()
        },
    );
    trust(&kh, &ctr_only);
    let conn = connect(cfg(&ctr_only, &kh), ScriptBroker::new(vec![password("pw")]))
        .await
        .unwrap();
    let n = conn.hops()[0].negotiated.clone().expect("negotiated names");
    assert_eq!(n.cipher, "aes256-ctr");
    assert!(n.mac.starts_with("hmac-sha2-"), "{n:?}");
}

/// SSH-111: deploying a public key over a real connection appends it once to `~/.ssh/authorized_keys` (HOME is a
/// temporary folder; the server runs exec requests with the local /bin/sh) and reports the target hop's account.
#[cfg(unix)]
#[tokio::test]
async fn deploy_public_key_appends_once() {
    use myterm_ssh::deploy::{DEPLOY_SCRIPT, DeployOutcome, deploy_public_key, deploy_target};
    use myterm_ssh::keys::{KeyGenRequest, KeyType, generate_key};
    let home = tempfile::tempdir().unwrap();
    let server = TestServer::start(
        1,
        ServerOpts {
            methods: vec![MethodKind::Password],
            password: Some("pw".into()),
            exec_shell: true,
            exec_home: Some(home.path().to_path_buf()),
            ..Default::default()
        },
    );
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let broker = ScriptBroker::new(vec![password("pw")]);
    let conn = connect(cfg(&server, &kh), broker).await.unwrap();
    assert_eq!(
        deploy_target(&conn).unwrap(),
        format!("{USER}@127.0.0.1:{}", server.port())
    );

    let keys = tempfile::tempdir().unwrap();
    let info = generate_key(&KeyGenRequest {
        key_type: KeyType::Ed25519,
        dir: keys.path().to_path_buf(),
        name: "id_ed25519".into(),
        comment: "me@laptop".into(),
        passphrase: None,
    })
    .unwrap()
    .info;
    let t = Duration::from_secs(10);
    assert_eq!(
        deploy_public_key(&conn, &info, t).await,
        Ok(DeployOutcome::Added)
    );
    assert_eq!(
        deploy_public_key(&conn, &info, t).await,
        Ok(DeployOutcome::AlreadyPresent)
    );
    let text = std::fs::read_to_string(home.path().join(".ssh/authorized_keys")).unwrap();
    assert_eq!(text, format!("{} me@laptop\n", info.openssh_public()));
    // The command string is the constant script; the key travelled on stdin only.
    assert_eq!(server.count(&format!("exec:sh -c '{DEPLOY_SCRIPT}'")), 2);
    let blob = info.openssh_public().split(' ').nth(1).unwrap().to_string();
    assert!(server.events().iter().all(|e| !e.contains(&blob)));
}

/// SSH-111: after deploy, the deployed key logs in to the host (login after deploy),
/// and ~/.ssh (0700) and authorized_keys (0600) have the right permissions.
#[cfg(unix)]
#[tokio::test]
async fn login_after_deploy_uses_deployed_key_and_right_perms() {
    use myterm_ssh::deploy::{DeployOutcome, deploy_public_key};
    use myterm_ssh::keys::KeyInfo;
    use myterm_ssh::{AgentSource, ConnectConfig, HopConfig};
    use russh::keys::ssh_key::private::Ed25519Keypair;
    use russh::keys::ssh_key::{LineEnding, PrivateKey};
    use std::os::unix::fs::PermissionsExt;
    use std::time::Duration;
    use support::*;

    // 1. Generate an Ed25519 key directly (to hold both PrivateKey and PublicKey).
    let keypair = Ed25519Keypair::random(&mut rand::rng()).unwrap();
    let private_key = PrivateKey::Ed25519(keypair);
    let public_key = private_key.public_key();
    let info = KeyInfo::from_public(&public_key);

    // 2. Write the private key (unencrypted OpenSSH) and the public key to a temp dir.
    let keys = tempfile::tempdir().unwrap();
    let private_path = keys.path().join("id_ed25519");
    let public_path = keys.path().join("id_ed25519.pub");
    let private_text = private_key.to_openssh(LineEnding::LF).unwrap();
    std::fs::write(&private_path, private_text.as_bytes()).unwrap();
    std::fs::set_permissions(&private_path, std::fs::Permissions::from_mode(0o600)).unwrap();
    let public_text = public_key.to_openssh().unwrap();
    std::fs::write(&public_path, format!("{public_text}\n").as_bytes()).unwrap();

    // 3. Start a server that accepts password (for the initial deploy connection)
    //    and this exact public key.
    let home = tempfile::tempdir().unwrap();
    let server = TestServer::start(
        1,
        ServerOpts {
            methods: vec![MethodKind::Password, MethodKind::PublicKey],
            password: Some("pw".into()),
            accepted_key: Some(public_key.clone()),
            exec_shell: true,
            exec_home: Some(home.path().to_path_buf()),
            ..Default::default()
        },
    );
    let (_d, kh) = tmp();
    trust(&kh, &server);

    // 4. Connect with password to deploy the key.
    let broker = support::ScriptBroker::new(vec![support::password("pw")]);
    let conn = connect(
        ConnectConfig::new(
            HopConfig::new("127.0.0.1", server.port(), USER),
            vec![kh.clone()],
        ),
        std::sync::Arc::new(broker),
    )
    .await
    .unwrap();

    // 5. Deploy the public key.
    assert_eq!(
        deploy_public_key(&conn, &info, Duration::from_secs(10)).await,
        Ok(DeployOutcome::Added)
    );

    // 6. Verify permissions: ~/.ssh is 0700, authorized_keys is 0600.
    let ssh_dir = home.path().join(".ssh");
    let ak = ssh_dir.join("authorized_keys");
    let ssh_meta = std::fs::metadata(&ssh_dir).unwrap();
    let ak_meta = std::fs::metadata(&ak).unwrap();
    assert_eq!(
        ssh_meta.permissions().mode() & 0o777,
        0o700,
        "{ssh_dir:?} must be 0700"
    );
    assert_eq!(
        ak_meta.permissions().mode() & 0o777,
        0o600,
        "{ak:?} must be 0600"
    );
    let ak_text = std::fs::read_to_string(&ak).unwrap();
    assert_eq!(ak_text, format!("{} me@laptop\n", info.openssh_public()));

    drop(conn);

    // 7. Log in with the deployed private key (no password, no agent).
    let mut hop = HopConfig::new("127.0.0.1", server.port(), USER);
    hop.identity_files = vec![private_path.clone()];
    hop.default_identity_files = Vec::new();
    let broker = support::ScriptBroker::new(vec![]);
    let conn = connect(
        ConnectConfig::new(hop, vec![kh]),
        std::sync::Arc::new(broker),
    )
    .await
    .unwrap();
    assert_eq!(
        server.count(&format!("auth:publickey:{USER}:ok")),
        1,
        "the deployed key must be accepted for login"
    );
    drop(conn);
}

/// R3 M1: a host that does not run the script (here the canned exec reply, exit 7) is never reported as added.
#[cfg(unix)]
#[tokio::test]
async fn deploy_on_a_host_without_the_script_is_an_error() {
    use myterm_ssh::deploy::deploy_public_key;
    use myterm_ssh::keys::{KeyGenRequest, KeyType, generate_key};
    let server = password_server("pw");
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let conn = connect(cfg(&server, &kh), ScriptBroker::new(vec![password("pw")]))
        .await
        .unwrap();
    let keys = tempfile::tempdir().unwrap();
    let info = generate_key(&KeyGenRequest {
        key_type: KeyType::Ed25519,
        dir: keys.path().to_path_buf(),
        name: "k".into(),
        comment: String::new(),
        passphrase: None,
    })
    .unwrap()
    .info;
    let err = deploy_public_key(&conn, &info, Duration::from_secs(10))
        .await
        .unwrap_err();
    assert!(err.contains("exit 7"), "{err}");
}

/// Issue #292: a saved session's remote command runs on a PTY instead of the login shell, as `ssh -t host cmd` does:
/// the PTY request comes first, then `exec` with the command verbatim, and no shell request.
#[tokio::test]
async fn a_remote_command_runs_on_a_pty_instead_of_the_shell() {
    let (server, c, _d) = key_server(31).await;
    let conn = connect(c, ScriptBroker::new(vec![])).await.unwrap();
    let mut shell = conn
        .open_command(Pty::new("xterm-256color", 100, 30), "sudo -i")
        .await
        .unwrap();
    let mut got = Vec::new();
    while !got.ends_with(b"ran: sudo -i\n") {
        match tokio::time::timeout(Duration::from_secs(5), shell.recv())
            .await
            .unwrap()
        {
            Some(ChannelEvent::Data(d)) => got.extend_from_slice(&d),
            Some(_) => {}
            None => break,
        }
    }
    assert!(got.ends_with(b"ran: sudo -i\n"), "{got:?}");
    assert_eq!(server.count("pty:xterm-256color:100x30"), 1);
    assert_eq!(server.count("exec:sudo -i"), 1);
    assert_eq!(server.count("shell"), 0, "no login shell");
    let log = server.events();
    let pty = log.iter().position(|l| l.starts_with("pty:")).unwrap();
    let exec = log.iter().position(|l| l.starts_with("exec:")).unwrap();
    assert!(pty < exec, "the PTY before the command: {log:?}");
    let long = "x".repeat(1025);
    for bad in ["", "  ", "a\0b", "a\nb", "a\rb", "a\x1bb", long.as_str()] {
        assert!(
            conn.open_command(Pty::new("xterm", 80, 24), bad)
                .await
                .is_err(),
            "{bad:?}"
        );
    }
    assert_eq!(
        server.count("exec:"),
        1,
        "nothing refused reached the server"
    );

    // A server that refuses the command: an error, and no login shell instead.
    let refused = conn
        .open_command(Pty::new("xterm", 80, 24), "refuse")
        .await
        .err()
        .expect("refused");
    assert!(
        matches!(refused, myterm_ssh::Error::RequestRefused(_)),
        "{refused:?}"
    );
    assert_eq!(server.count("shell"), 0, "no shell fallback");
}
