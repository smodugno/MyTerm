//! SSH-007: FIDO/sk hardware keys — end-to-end mock agent test (no hardware key).
//!
//! A mock SSH agent speaks the SSH agent protocol over a named pipe (Windows). It answers
//! REQUEST_IDENTITIES with a single sk-ssh-ed25519 key and hangs on SIGN_REQUEST2, so the
//! client's `agent_sign_timeout` fires, sets the sk_timed_out flag and returns
//! `Error::SkTouchTimeout` instead of falling through to the next identity (REG-028). The
//! TouchKey notice is emitted before the sign attempt.

mod support;

use myterm_ssh::{AgentSource, ConnectConfig, Error, HopConfig, KnownHosts};
use russh::MethodKind;
use russh::keys::ssh_key::PrivateKey;
use russh::keys::ssh_key::private::Ed25519Keypair;
use russh::keys::ssh_key::public::{Ed25519PublicKey, PublicKey, SkEd25519};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

const USER: &str = "tester";

fn tmp() -> (tempfile::TempDir, PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let kh = d.path().join("known_hosts");
    (d, kh)
}

fn trust(known_hosts: &Path, server: &support::TestServer) {
    KnownHosts::add(
        known_hosts,
        "127.0.0.1",
        server.port(),
        &server.host_key,
        false,
    )
    .unwrap();
}

/// Mock agent over a named pipe: answers REQUEST_IDENTITIES with one sk key, hangs on SIGN_REQUEST2.
struct MockAgent {
    pipe_name: String,
    sk_blob: Vec<u8>,
}

impl MockAgent {
    fn new(sk_blob: Vec<u8>) -> Self {
        let pipe_name = format!(r"\\.\pipe\myterm-mock-sk-{}", std::process::id());
        Self { pipe_name, sk_blob }
    }

    #[allow(clippy::while_let_loop)] // streaming read loop: breaks on EOF/short reads by design
    async fn serve(self) {
        #[cfg(windows)]
        {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            use tokio::net::windows::named_pipe::ServerOptions;
            loop {
                // One pipe instance per client; re-create after the client disconnects.
                let mut server = match ServerOptions::new().create(&self.pipe_name) {
                    Ok(s) => s,
                    Err(_) => break,
                };
                if server.connect().await.is_err() {
                    break;
                }
                let mut buf = vec![0u8; 65536];
                loop {
                    let n = match server.read(&mut buf).await {
                        Ok(n) => n,
                        Err(_) => break,
                    };
                    if n == 0 || n < 4 {
                        break;
                    }
                    let len = u32::from_be_bytes(buf[..4].try_into().unwrap()) as usize;
                    let total = 4 + len;
                    if len == 0 || buf.len() < total {
                        break;
                    }
                    let msg = &buf[4..total];
                    let ty = msg.first().copied().unwrap_or(0);
                    match ty {
                        // REQUEST_IDENTITIES (11) -> IDENTITIES_ANSWER (12).
                        11 => {
                            let mut resp = Vec::new();
                            resp.push(12u8);
                            resp.extend_from_slice(&1u32.to_be_bytes());
                            resp.extend_from_slice(&(self.sk_blob.len() as u32).to_be_bytes());
                            resp.extend_from_slice(&self.sk_blob);
                            let comment = b"mock-sk";
                            resp.extend_from_slice(&(comment.len() as u32).to_be_bytes());
                            resp.extend_from_slice(comment);
                            let mut out = Vec::new();
                            out.extend_from_slice(&(resp.len() as u32).to_be_bytes());
                            out.extend_from_slice(&resp);
                            if server.write_all(&out).await.is_err() {
                                break;
                            }
                        }
                        // SIGN_REQUEST2 (0x3e): hang -> client times out.
                        0x3e => {
                            tokio::time::sleep(Duration::from_secs(30)).await;
                        }
                        _ => {
                            // FAILURE (5)
                            if server.write_all(&[0u8, 5]).await.is_err() {
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(windows)]
#[tokio::test]
async fn sk_touch_timeout_is_reported_and_no_fallthrough() {
    // Build an sk-ed25519 public key from a fixed Ed25519 keypair (no hardware key).
    let priv_key = PrivateKey::from(Ed25519Keypair::from_seed(&[7u8; 32]));
    let ed: Ed25519PublicKey = priv_key.public_key().key_data().ed25519().copied().unwrap();
    let sk: SkEd25519 = ed.into();
    let sk_public: PublicKey = sk.clone().into();
    let sk_blob = sk_public.to_bytes().unwrap();

    let agent = MockAgent::new(sk_blob);
    let pipe_name = agent.pipe_name.clone();
    let _handle = tokio::spawn(async move { agent.serve().await });
    tokio::time::sleep(Duration::from_millis(200)).await;

    let server = support::TestServer::start(
        1,
        support::ServerOpts {
            methods: vec![MethodKind::PublicKey],
            accepted_key: Some(sk_public.clone()),
            ..Default::default()
        },
    );
    let (_d, kh) = tmp();
    trust(&kh, &server);

    let broker_shared = support::ScriptBroker::new(vec![support::accept_host()]);

    let mut c = ConnectConfig::new(
        HopConfig::new("127.0.0.1", server.port(), USER),
        vec![kh.clone()],
    );
    c.agent = AgentSource::Path(PathBuf::from(pipe_name));
    c.agent_timeout = Duration::from_secs(5);
    c.agent_sign_timeout = Duration::from_secs(2);
    c.timeout = Duration::from_secs(10);

    let res = myterm_ssh::connect(c, Arc::clone(&broker_shared)).await;
    match res {
        Err(Error::SkTouchTimeout { .. }) => {}
        other => panic!("expected SkTouchTimeout, got {other:?}"),
    }

    // The broker should have received a TouchKey notice before the sign attempt.
    let notices = broker_shared.notices();
    assert!(
        notices
            .iter()
            .any(|(_, n)| matches!(n, myterm_ssh::Notice::TouchKey { .. })),
        "TouchKey notice must be emitted; got {notices:?}"
    );
}
