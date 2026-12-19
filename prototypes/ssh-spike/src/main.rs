//! THROWAWAY T2.4 spike: russh 0.65 against the MyTerm SSH fixtures (test-infrastructure/ssh).
//! Host keys are accepted blindly HERE ONLY because these are local test containers; product code must
//! verify against known_hosts (SSH-008). Run: `cargo xtask ssh-fixtures up`, then `cargo run --release` in this dir.

use anyhow::{Context, Result, anyhow, bail};
use russh::client::{self, AuthResult, Config, Handle, KeyboardInteractiveAuthResponse};
use russh::keys::{PrivateKeyWithHashAlg, load_openssh_certificate, load_secret_key};
use russh::{ChannelMsg, Preferred, cipher, kex, mac};
use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::AsyncReadExt;

const HOST: &str = "127.0.0.1";
const PASSWORD: &str = "tester-password"; // fixture credential (README), not a secret
const MFA_PASSWORD: &str = "mfa-password";
const TOTP_SECRET: &str = "JBSWY3DPEHPK3PXP";

struct TestHandler;

impl client::Handler for TestHandler {
    type Error = russh::Error;
    async fn check_server_key(&mut self, _key: &russh::keys::PublicKeyOrCertificate) -> Result<bool, Self::Error> {
        Ok(true) // TEST FIXTURES ONLY: see module docs.
    }
}

fn keys_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test-infrastructure/ssh/.generated")
}

fn config(preferred: Option<Preferred>) -> Arc<Config> {
    let mut c = Config { inactivity_timeout: Some(Duration::from_secs(30)), nodelay: true, ..Default::default() };
    if let Some(p) = preferred {
        c.preferred = p;
    }
    Arc::new(c)
}

async fn connect(port: u16, preferred: Option<Preferred>) -> Result<Handle<TestHandler>> {
    let h = tokio::time::timeout(Duration::from_secs(10), client::connect(config(preferred), (HOST, port), TestHandler))
        .await
        .context("connect timeout")??;
    Ok(h)
}

fn ok(r: AuthResult) -> Result<()> {
    match r {
        AuthResult::Success => Ok(()),
        AuthResult::Failure { remaining_methods, partial_success } => {
            bail!("auth failed (remaining {remaining_methods:?}, partial {partial_success})")
        }
    }
}

async fn auth_key(h: &mut Handle<TestHandler>) -> Result<()> {
    let key = load_secret_key(keys_dir().join("client_ed25519"), None)?;
    let hash = h.best_supported_rsa_hash().await?.flatten();
    ok(h.authenticate_publickey("tester", PrivateKeyWithHashAlg::new(Arc::new(key), hash)).await?)
}

async fn exec(h: &Handle<TestHandler>, cmd: &str) -> Result<(Vec<u8>, Option<u32>)> {
    let mut ch = h.channel_open_session().await?;
    ch.exec(true, cmd).await?;
    let mut out = Vec::new();
    let mut status = None;
    while let Some(msg) = ch.wait().await {
        match msg {
            ChannelMsg::Data { data } => out.extend_from_slice(&data),
            ChannelMsg::ExitStatus { exit_status } => status = Some(exit_status),
            ChannelMsg::Close => break,
            _ => {}
        }
    }
    Ok((out, status))
}

fn base32_decode(s: &str) -> Vec<u8> {
    let (mut bits, mut acc, mut out) = (0u32, 0u32, Vec::new());
    for c in s.bytes().filter(|c| *c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'2'..=b'7' => c - b'2' + 26,
            _ => continue,
        } as u32;
        acc = (acc << 5) | v;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    out
}

fn totp_now() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("clock").as_secs();
    totp_lite::totp_custom::<totp_lite::Sha1>(30, 6, &base32_decode(TOTP_SECRET), t)
}

fn rss_kib() -> u64 {
    let out = std::process::Command::new("ps").args(["-o", "rss=", "-p", &std::process::id().to_string()]).output();
    out.ok().and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse().ok()).unwrap_or(0)
}

async fn case(name: &str, f: impl std::future::Future<Output = Result<String>>) {
    let t = Instant::now();
    let r = f.await;
    let ms = t.elapsed().as_millis();
    match r {
        Ok(detail) => println!("| {name} | PASS | {ms} ms | {detail} |"),
        Err(e) => println!("| {name} | FAIL | {ms} ms | {} |", format!("{e:#}").replace('|', "/")),
    }
}

async fn sftp_download(port: u16, path: &str) -> Result<String> {
    let mut h = connect(port, None).await?;
    auth_key(&mut h).await?;
    let ch = h.channel_open_session().await?;
    ch.request_subsystem(true, "sftp").await?;
    let sftp = russh_sftp::client::SftpSession::new(ch.into_stream()).await?;
    let t = Instant::now();
    let mut f = sftp.open(path).await?;
    let mut buf = vec![0u8; 1 << 20];
    let mut total = 0u64;
    loop {
        let n = f.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        total += n as u64;
    }
    let s = t.elapsed().as_secs_f64();
    Ok(format!("{total} bytes in {s:.2} s = {:.1} MB/s", total as f64 / s / 1e6))
}

#[tokio::main]
async fn main() -> Result<()> {
    println!("| Case | Result | Time | Detail |\n|---|---|---|---|");

    case("password auth + exec (modern)", async {
        let mut h = connect(2201, None).await?;
        ok(h.authenticate_password("tester", PASSWORD).await?)?;
        let (out, st) = exec(&h, "echo ok").await?;
        Ok(format!("exit {st:?}, out {:?}", String::from_utf8_lossy(&out).trim()))
    })
    .await;

    case("ed25519 public key (modern)", async {
        let mut h = connect(2201, None).await?;
        auth_key(&mut h).await?;
        let (out, _) = exec(&h, "ssh -V 2>&1; uname -sr").await?;
        Ok(String::from_utf8_lossy(&out).replace('\n', " · "))
    })
    .await;

    case("legacy-only server, default prefs (must FAIL)", async {
        match connect(2202, None).await {
            Ok(_) => Err(anyhow!("connected without opt-in: legacy algorithms are not off by default")),
            Err(e) => Ok(format!("refused as expected: {e:#}")),
        }
    })
    .await;

    case("legacy-only server, explicit opt-in", async {
        let p = Preferred {
            kex: Cow::Owned(vec![kex::DH_G14_SHA1, kex::DH_G1_SHA1]),
            key: Cow::Owned(vec![russh::keys::Algorithm::Rsa { hash: None }]),
            cipher: Cow::Owned(vec![cipher::AES_128_CBC, cipher::AES_256_CBC]),
            mac: Cow::Owned(vec![mac::HMAC_SHA1]),
            ..Preferred::DEFAULT
        };
        let mut h = connect(2202, Some(p)).await?;
        ok(h.authenticate_password("tester", PASSWORD).await?)?;
        let (out, _) = exec(&h, "echo ok-legacy").await?;
        Ok(String::from_utf8_lossy(&out).trim().to_string())
    })
    .await;

    case("keyboard-interactive TOTP + password (kbdint)", async {
        let mut h = connect(2203, None).await?;
        let mut resp = h.authenticate_keyboard_interactive_start("mfa", None).await?;
        let mut prompts_seen = Vec::new();
        for _ in 0..5 {
            match resp {
                KeyboardInteractiveAuthResponse::Success => {
                    return Ok(format!("prompts answered: {}", prompts_seen.join(" → ")));
                }
                KeyboardInteractiveAuthResponse::Failure { .. } => bail!("rejected after {prompts_seen:?}"),
                KeyboardInteractiveAuthResponse::InfoRequest { prompts, .. } => {
                    let answers = prompts
                        .iter()
                        .map(|p| {
                            prompts_seen.push(format!("{:?}(echo={})", p.prompt.trim(), p.echo));
                            if p.prompt.to_lowercase().contains("verification") { totp_now() } else { MFA_PASSWORD.to_string() }
                        })
                        .collect();
                    resp = h.authenticate_keyboard_interactive_respond(answers).await?;
                }
            }
        }
        bail!("too many rounds")
    })
    .await;

    case("OpenSSH user certificate (cert-only server)", async {
        let mut h = connect(2205, None).await?;
        let key = load_secret_key(keys_dir().join("client_ed25519"), None)?;
        let cert = load_openssh_certificate(keys_dir().join("client_ed25519-cert.pub"))?;
        ok(h.authenticate_openssh_cert("tester", Arc::new(key), cert).await?)?;
        let (out, _) = exec(&h, "echo ok-cert").await?;
        Ok(String::from_utf8_lossy(&out).trim().to_string())
    })
    .await;

    case("jump host: bastion → direct-tcpip → target", async {
        let mut bastion = connect(2206, None).await?;
        auth_key(&mut bastion).await?;
        let ch = bastion.channel_open_direct_tcpip("target", 22, "127.0.0.1", 0).await?;
        let mut inner = client::connect_stream(config(None), ch.into_stream(), TestHandler).await?;
        auth_key(&mut inner).await?;
        let (out, _) = exec(&inner, "echo ok via jump from $(hostname)").await?;
        Ok(String::from_utf8_lossy(&out).trim().to_string())
    })
    .await;

    case("no SFTP subsystem: SFTP fails, shell keeps working (REG-017)", async {
        let mut h = connect(2204, None).await?;
        auth_key(&mut h).await?;
        let ch = h.channel_open_session().await?;
        let sub = ch.request_subsystem(true, "sftp").await;
        let sftp = match sub {
            Ok(()) => tokio::time::timeout(Duration::from_secs(5), russh_sftp::client::SftpSession::new(ch.into_stream())).await,
            Err(e) => return Ok(format!("subsystem refused: {e}; then shell: {}", exec_ok(&h).await?)),
        };
        let note = match sftp {
            Ok(Ok(_)) => bail!("SFTP unexpectedly worked"),
            Ok(Err(e)) => format!("SFTP error: {e}"),
            Err(_) => "SFTP init timed out (5 s)".to_string(),
        };
        Ok(format!("{note}; shell on same connection: {}", exec_ok(&h).await?))
    })
    .await;

    case("SFTP download 64 MiB, LAN (OpenSSH sftp: 0.46 s)", sftp_download(2201, "data/64M.bin")).await;
    case("SFTP download 64 MiB, +50 ms (OpenSSH sftp: 3.28 s)", sftp_download(2207, "data/64M.bin")).await;

    case("flood: 256 MiB over one exec channel (throughput, RSS growth)", async {
        let mut h = connect(2201, None).await?;
        auth_key(&mut h).await?;
        let before = rss_kib();
        let mut ch = h.channel_open_session().await?;
        ch.exec(true, "head -c 268435456 /dev/zero").await?;
        let t = Instant::now();
        let (mut total, mut peak) = (0u64, before);
        while let Some(msg) = ch.wait().await {
            match msg {
                ChannelMsg::Data { data } => {
                    total += data.len() as u64;
                    if total % (32 << 20) < data.len() as u64 {
                        peak = peak.max(rss_kib());
                    }
                }
                ChannelMsg::Close => break,
                _ => {}
            }
        }
        let s = t.elapsed().as_secs_f64();
        Ok(format!(
            "{} MiB in {s:.2} s = {:.0} MB/s; RSS {} → peak {} MiB",
            total >> 20,
            total as f64 / s / 1e6,
            before / 1024,
            peak / 1024
        ))
    })
    .await;

    for port in [2201u16, 2207] {
        let label = if port == 2201 { "LAN" } else { "+50 ms" };
        case(&format!("shared transport ({label}): echo latency idle vs during SFTP bulk on SAME connection (ARCH-001 gate 5)"), shared_transport(port)).await;
    }

    Ok(())
}

/// Keystroke-echo latency on an interactive channel (`cat`), first idle, then while a 64 MiB SFTP download
/// runs on the same SSH connection. 60 single-byte "keystrokes" each, 50 ms apart.
async fn shared_transport(port: u16) -> Result<String> {
    let mut h = connect(port, None).await?;
    auth_key(&mut h).await?;
    let h = Arc::new(h);
    let mut echo = h.channel_open_session().await?;
    echo.exec(true, "stty raw -echo 2>/dev/null; cat").await?;

    async fn probe(ch: &mut russh::Channel<client::Msg>, n: usize) -> Result<Vec<f64>> {
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let byte = [b'a' + (i % 26) as u8];
            let t = Instant::now();
            ch.data(&byte[..]).await?;
            loop {
                match tokio::time::timeout(Duration::from_secs(10), ch.wait()).await {
                    Ok(Some(ChannelMsg::Data { data })) if data.contains(&byte[0]) => break,
                    Ok(Some(_)) => continue,
                    Ok(None) => bail!("echo channel closed"),
                    Err(_) => bail!("echo timeout"),
                }
            }
            out.push(t.elapsed().as_secs_f64() * 1000.0);
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        Ok(out)
    }
    fn pct(v: &mut [f64], p: f64) -> f64 {
        v.sort_by(f64::total_cmp);
        v[((p / 100.0) * v.len() as f64).ceil().max(1.0) as usize - 1]
    }

    let mut idle = probe(&mut echo, 60).await?;

    let h2 = h.clone();
    let bulk = tokio::spawn(async move {
        let ch = h2.channel_open_session().await?;
        ch.request_subsystem(true, "sftp").await?;
        let sftp = russh_sftp::client::SftpSession::new(ch.into_stream()).await?;
        let t = Instant::now();
        let mut f = sftp.open("data/64M.bin").await?;
        let mut buf = vec![0u8; 1 << 20];
        let mut total = 0u64;
        loop {
            let n = f.read(&mut buf).await?;
            if n == 0 {
                break;
            }
            total += n as u64;
        }
        anyhow::Ok((total, t.elapsed().as_secs_f64()))
    });
    tokio::time::sleep(Duration::from_millis(300)).await; // let the transfer ramp up
    let mut busy = probe(&mut echo, 60).await?;
    let (total, secs) = bulk.await??;
    Ok(format!(
        "idle p50 {:.1} / p99 {:.1} ms · during bulk p50 {:.1} / p99 {:.1} ms · bulk {:.1} MB/s",
        pct(&mut idle, 50.0),
        pct(&mut idle, 99.0),
        pct(&mut busy, 50.0),
        pct(&mut busy, 99.0),
        total as f64 / secs / 1e6
    ))
}

async fn exec_ok(h: &Handle<TestHandler>) -> Result<String> {
    let (out, st) = exec(h, "echo shell-ok").await?;
    Ok(format!("{} (exit {st:?})", String::from_utf8_lossy(&out).trim()))
}
