//! Local HTTPS test server (rustls, a test CA made at test time) and an HTTP CONNECT proxy, for the network tests.
//! Every host name resolves to the one local server, so redirects between "github.com", the release-asset host and
//! "evil.example" are exercised without any real network.

use crate::net::Resolver;
use crate::proxy::Proxy;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Names on the server certificate.
const NAMES: [&str; 8] = [
    "github.com",
    "api.github.com",
    "*.githubusercontent.com",
    "MyTerm.org",
    "evil.example",
    "mirror.corp.test",
    "public.mirror.test",
    "localhost",
];

/// A parsed request.
#[derive(Debug, Clone)]
pub struct Request {
    pub path: String,
    pub host: String,
    pub range: Option<u64>,
}

/// What the server answers.
#[derive(Clone)]
pub struct Reply {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    chunked: bool,
    hang: bool,
    truncate: Option<usize>,
}

impl Reply {
    pub fn status(status: u16) -> Reply {
        Reply {
            status,
            headers: Vec::new(),
            body: Vec::new(),
            chunked: false,
            hang: false,
            truncate: None,
        }
    }
    pub fn ok(body: Vec<u8>) -> Reply {
        Reply {
            body,
            ..Reply::status(200)
        }
    }
    pub fn chunked(body: Vec<u8>) -> Reply {
        Reply {
            chunked: true,
            ..Reply::ok(body)
        }
    }
    pub fn redirect(location: &str) -> Reply {
        Reply::status(302).header("Location", location)
    }
    pub fn hang() -> Reply {
        Reply {
            hang: true,
            ..Reply::status(200)
        }
    }
    /// A 206 for `data[start..]`.
    pub fn partial(data: &[u8], start: u64) -> Reply {
        let s = start as usize;
        Reply {
            body: data[s..].to_vec(),
            ..Reply::status(206)
        }
        .header(
            "Content-Range",
            &format!("bytes {}-{}/{}", s, data.len() - 1, data.len()),
        )
    }
    pub fn header(mut self, k: &str, v: &str) -> Reply {
        self.headers.push((k.into(), v.into()));
        self
    }
    /// Send the full Content-Length but only `n` body bytes, then close.
    pub fn truncate_at(mut self, n: usize) -> Reply {
        self.truncate = Some(n);
        self
    }
}

type Handler = Arc<dyn Fn(&Request) -> Reply + Send + Sync>;

pub struct Server {
    port: u16,
    ca: CertificateDer<'static>,
    requests: Arc<Mutex<Vec<String>>>,
    resolved: Arc<Mutex<Vec<String>>>,
}

fn tls_material() -> (
    CertificateDer<'static>,
    CertificateDer<'static>,
    PrivateKeyDer<'static>,
) {
    use rcgen::{BasicConstraints, CertificateParams, CertifiedIssuer, DnType, IsCa, KeyPair};
    let mut p = CertificateParams::new(Vec::<String>::new()).expect("params");
    p.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    p.distinguished_name
        .push(DnType::CommonName, "MyTerm update test CA");
    let ca = CertifiedIssuer::self_signed(p, KeyPair::generate().expect("key")).expect("ca");
    let key = KeyPair::generate().expect("key");
    let leaf = CertificateParams::new(NAMES.iter().map(|s| s.to_string()).collect::<Vec<_>>())
        .expect("params")
        .signed_by(&key, &ca)
        .expect("leaf");
    (
        ca.der().clone(),
        leaf.der().clone(),
        PrivateKeyDer::Pkcs8(key.serialize_der().into()),
    )
}

fn read_request_head<R: BufRead>(r: &mut R) -> Option<String> {
    let mut head = String::new();
    loop {
        let mut line = String::new();
        if r.read_line(&mut line).ok()? == 0 {
            return None;
        }
        head.push_str(&line);
        if line == "\r\n" || head.len() > 32 * 1024 {
            return Some(head);
        }
    }
}

fn serve(
    stream: TcpStream,
    tls: Arc<rustls::ServerConfig>,
    handler: Handler,
    log: Arc<Mutex<Vec<String>>>,
) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let Ok(conn) = rustls::ServerConnection::new(tls) else {
        return;
    };
    let mut tls = rustls::StreamOwned::new(conn, stream);
    let head = {
        let mut r = BufReader::new(&mut tls);
        read_request_head(&mut r)
    };
    let Some(head) = head else { return };
    log.lock().expect("log").push(head.clone());
    let first = head.lines().next().unwrap_or("");
    let path = first.split(' ').nth(1).unwrap_or("/").to_string();
    let header = |name: &str| {
        head.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.eq_ignore_ascii_case(name).then(|| v.trim().to_string())
        })
    };
    let req = Request {
        path,
        host: header("host").unwrap_or_default(),
        range: header("range")
            .and_then(|r| {
                r.strip_prefix("bytes=")
                    .map(|s| s.trim_end_matches('-').to_string())
            })
            .and_then(|s| s.parse().ok()),
    };
    let reply = handler(&req);
    if reply.hang {
        std::thread::sleep(Duration::from_secs(5));
        return;
    }
    let mut out = format!("HTTP/1.1 {} Test\r\n", reply.status);
    for (k, v) in &reply.headers {
        out.push_str(&format!("{k}: {v}\r\n"));
    }
    if reply.chunked {
        out.push_str("Transfer-Encoding: chunked\r\n");
    } else {
        out.push_str(&format!("Content-Length: {}\r\n", reply.body.len()));
    }
    out.push_str("Connection: close\r\n\r\n");
    let _ = tls.write_all(out.as_bytes());
    if reply.chunked {
        for c in reply.body.chunks(5000) {
            let _ = tls.write_all(format!("{:x};ext=1\r\n", c.len()).as_bytes());
            let _ = tls.write_all(c);
            let _ = tls.write_all(b"\r\n");
        }
        let _ = tls.write_all(b"0\r\n\r\n");
    } else {
        let n = reply
            .truncate
            .unwrap_or(reply.body.len())
            .min(reply.body.len());
        let _ = tls.write_all(&reply.body[..n]);
    }
    let _ = tls.flush();
    if reply.truncate.is_none() {
        tls.conn.send_close_notify();
        let _ = tls.flush();
    }
}

impl Server {
    pub fn start(handler: impl Fn(&Request) -> Reply + Send + Sync + 'static) -> Server {
        let (ca, leaf, key) = tls_material();
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let tls = Arc::new(
            rustls::ServerConfig::builder_with_provider(provider)
                .with_protocol_versions(&[&rustls::version::TLS13, &rustls::version::TLS12])
                .expect("versions")
                .with_no_client_auth()
                .with_single_cert(vec![leaf], key)
                .expect("cert"),
        );
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let handler: Handler = Arc::new(handler);
        let log = requests.clone();
        std::thread::spawn(move || {
            for s in listener.incoming().flatten() {
                let (tls, handler, log) = (tls.clone(), handler.clone(), log.clone());
                std::thread::spawn(move || serve(s, tls, handler, log));
            }
        });
        Server {
            port,
            ca,
            requests,
            resolved: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Client TLS trusting only this server's test CA.
    pub fn client_tls(&self) -> Arc<rustls::ClientConfig> {
        let mut roots = rustls::RootCertStore::empty();
        roots.add(self.ca.clone()).expect("root");
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        Arc::new(
            rustls::ClientConfig::builder_with_provider(provider)
                .with_protocol_versions(&[&rustls::version::TLS13, &rustls::version::TLS12])
                .expect("versions")
                .with_root_certificates(roots)
                .with_no_client_auth(),
        )
    }

    pub fn resolver(&self) -> Arc<dyn Resolver> {
        Arc::new(LocalResolver {
            port: self.port,
            seen: self.resolved.clone(),
        })
    }

    /// Request heads received, in order.
    pub fn requests(&self) -> Vec<String> {
        self.requests.lock().expect("log").clone()
    }

    /// Host names the client looked up (one per connection attempt).
    pub fn resolved(&self) -> Vec<String> {
        self.resolved.lock().expect("log").clone()
    }

    /// A CONNECT proxy in front of this server (`auth`: always answer 407).
    pub fn proxy(&self, auth: bool) -> ProxyServer {
        ProxyServer::start(Some(self.port), auth)
    }
}

struct LocalResolver {
    port: u16,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Resolver for LocalResolver {
    fn resolve(&self, host: &str, _port: u16, _t: Duration) -> std::io::Result<Vec<SocketAddr>> {
        self.seen.lock().expect("log").push(host.to_string());
        Ok(vec![SocketAddr::from(([127, 0, 0, 1], self.port))])
    }
}

/// A CONNECT proxy that records what it was asked and every TCP connection it accepted.
pub struct ProxyServer {
    port: u16,
    lines: Arc<Mutex<Vec<String>>>,
    accepted: Arc<Mutex<usize>>,
}

impl ProxyServer {
    /// `upstream`: the port every tunnel goes to (`None`: a listener that only counts connections).
    pub fn start(upstream: Option<u16>, auth: bool) -> ProxyServer {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let lines = Arc::new(Mutex::new(Vec::new()));
        let accepted = Arc::new(Mutex::new(0usize));
        let (l2, a2) = (lines.clone(), accepted.clone());
        std::thread::spawn(move || {
            for s in listener.incoming().flatten() {
                *a2.lock().expect("n") += 1;
                let l3 = l2.clone();
                std::thread::spawn(move || {
                    let mut client = s;
                    let head = {
                        let mut r = BufReader::new(&mut client);
                        read_request_head(&mut r)
                    };
                    let Some(head) = head else { return };
                    l3.lock()
                        .expect("l")
                        .push(head.lines().next().unwrap_or("").to_string());
                    let Some(up) = upstream.filter(|_| !auth) else {
                        let _ = client.write_all(
                            b"HTTP/1.1 407 Proxy Authentication Required\r\nContent-Length: 0\r\n\r\n",
                        );
                        return;
                    };
                    let Ok(server) = TcpStream::connect(("127.0.0.1", up)) else {
                        return;
                    };
                    let _ = client.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n");
                    let (mut c2, mut s2) = (
                        client.try_clone().expect("clone"),
                        server.try_clone().expect("clone"),
                    );
                    let mut server = server;
                    std::thread::spawn(move || {
                        let _ = std::io::copy(&mut c2, &mut s2);
                    });
                    let mut buf = [0u8; 16 * 1024];
                    while let Ok(n) = server.read(&mut buf) {
                        if n == 0 || client.write_all(&buf[..n]).is_err() {
                            break;
                        }
                    }
                });
            }
        });
        ProxyServer {
            port,
            lines,
            accepted,
        }
    }

    pub fn addr(&self) -> Proxy {
        Proxy {
            host: "127.0.0.1".into(),
            port: self.port,
        }
    }

    pub fn connects(&self) -> Vec<String> {
        self.lines.lock().expect("l").clone()
    }

    /// TCP connections accepted (the socket-level count).
    pub fn accepted(&self) -> usize {
        *self.accepted.lock().expect("n")
    }
}
