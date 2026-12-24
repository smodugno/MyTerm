use crate::broker::HopLabel;
use std::time::Duration;

/// Connection and channel errors. Messages never contain secrets; they name the hop so a failure at hop N is attributable.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid configuration: {0}")]
    Config(String),

    #[error("{hop}: could not read known_hosts: {source}")]
    KnownHosts {
        hop: Box<HopLabel>,
        #[source]
        source: std::io::Error,
    },

    #[error("{hop}: {phase} timed out after {timeout:?}")]
    Timeout {
        hop: Box<HopLabel>,
        phase: &'static str,
        timeout: Duration,
    },

    #[error("{hop}: network: {source}")]
    Network {
        hop: Box<HopLabel>,
        #[source]
        source: std::io::Error,
    },

    /// The host key differs from the recorded one. Always refused; nothing was sent.
    #[error(
        "{hop}: HOST KEY CHANGED (expected {expected}, server presented {got}, known_hosts line {line}). Not connecting."
    )]
    HostKeyChanged {
        hop: Box<HopLabel>,
        expected: String,
        got: String,
        line: usize,
    },

    #[error("{hop}: host key {fingerprint} is marked @revoked. Not connecting.")]
    HostKeyRevoked {
        hop: Box<HopLabel>,
        fingerprint: String,
    },

    /// `@cert-authority` covers the host or the server presented a host certificate: not validated by this engine yet.
    #[error("{hop}: host key {fingerprint} can't be verified: {reason}. Not connecting.")]
    HostKeyUnsupported {
        hop: Box<HopLabel>,
        fingerprint: String,
        reason: &'static str,
    },

    /// The server presented a host certificate signed by a CA listed in `@cert-authority`, but the certificate is
    /// outside its validity period. REG-027.
    #[error(
        "{hop}: host certificate {fingerprint} is not within its validity period. Not connecting."
    )]
    HostKeyCertExpired {
        hop: Box<HopLabel>,
        fingerprint: String,
    },

    /// The server presented a host certificate signed by a trusted CA, but the connection host is not among the
    /// certificate's valid principals. REG-027.
    #[error(
        "{hop}: host certificate {fingerprint} is not valid for this host (principal mismatch). Not connecting."
    )]
    HostKeyCertWrongPrincipal {
        hop: Box<HopLabel>,
        fingerprint: String,
    },

    /// The server presented a host certificate that no CA listed in `@cert-authority` for this host signed.
    #[error(
        "{hop}: host certificate {fingerprint} is not signed by a trusted CA for this host. Not connecting."
    )]
    HostKeyCertUntrusted {
        hop: Box<HopLabel>,
        fingerprint: String,
    },

    /// The user certificate offered for authentication is outside its validity period.
    #[error("{hop}: user certificate is not within its validity period")]
    UserCertExpired { hop: Box<HopLabel> },

    /// The user certificate does not list the login user among its valid principals.
    #[error("{hop}: user certificate is not valid for user {user}")]
    UserCertWrongPrincipal { hop: Box<HopLabel>, user: String },

    /// A known_hosts entry for this host can't be read (unsupported key type, broken line), so the presented key can't be
    /// compared with it. Treated like Changed: the host is pinned, this is not a first use.
    #[error(
        "{hop}: known_hosts line {line} pins this host but can't be read ({reason}); server presented {got}. Not connecting."
    )]
    HostKeyUnverifiable {
        hop: Box<HopLabel>,
        got: String,
        line: usize,
        reason: String,
    },

    /// The host key is unknown and the broker did not accept it.
    #[error("{hop}: unknown host key {fingerprint} was not accepted")]
    HostKeyNotAccepted {
        hop: Box<HopLabel>,
        fingerprint: String,
    },

    #[error("{hop}: cancelled")]
    Cancelled { hop: Box<HopLabel> },

    /// Waiting for user presence on a FIDO/security key (sk-*) timed out before the signature completed.
    #[error("{hop}: waiting for touch on security key {fingerprint} timed out")]
    SkTouchTimeout {
        hop: Box<HopLabel>,
        fingerprint: String,
    },

    #[error("{hop}: wrong passphrase for {path}")]
    WrongPassphrase { hop: Box<HopLabel>, path: String },

    #[error("{hop}: authentication failed (tried: {tried}; server accepts: {remaining})")]
    AuthFailed {
        hop: Box<HopLabel>,
        tried: String,
        remaining: String,
    },

    #[error("{hop}: jump channel to {to} refused: {reason}")]
    JumpRefused {
        hop: Box<HopLabel>,
        to: String,
        reason: String,
    },

    /// The proxy (SOCKS5, HTTP CONNECT or ProxyCommand) in front of the first hop failed. Never contains a credential.
    #[error("{hop}: proxy {proxy}: {message}")]
    Proxy {
        hop: Box<HopLabel>,
        proxy: String,
        message: String,
    },

    #[error("{hop}: the server closed the connection: {message}")]
    ServerClosed { hop: Box<HopLabel>, message: String },

    /// russh's error, as text (its types are not part of this crate's API: F21).
    #[error("{hop}: ssh protocol: {message}")]
    Protocol { hop: Box<HopLabel>, message: String },

    #[error("channel: {0}")]
    Channel(String),

    #[error("the server refused the {0} request")]
    RequestRefused(&'static str),

    #[error("SFTP unavailable: {0}")]
    SftpUnavailable(String),

    #[error("port forward: {0}")]
    Forward(String),

    #[error("connection closed")]
    Closed,
}

impl Error {
    /// A coarse category for diagnostics (SSH-002): network, host-key, auth, protocol, server, cancelled, config, channel.
    pub fn category(&self) -> &'static str {
        match self {
            Error::Config(_) | Error::KnownHosts { .. } => "config",
            Error::Timeout { .. }
            | Error::Network { .. }
            | Error::JumpRefused { .. }
            | Error::Proxy { .. } => "network",
            Error::HostKeyChanged { .. }
            | Error::HostKeyRevoked { .. }
            | Error::HostKeyUnsupported { .. }
            | Error::HostKeyUnverifiable { .. }
            | Error::HostKeyNotAccepted { .. }
            | Error::HostKeyCertExpired { .. }
            | Error::HostKeyCertWrongPrincipal { .. }
            | Error::HostKeyCertUntrusted { .. } => "host-key",
            Error::Cancelled { .. } => "cancelled",
            Error::SkTouchTimeout { .. } => "auth",
            Error::WrongPassphrase { .. } | Error::AuthFailed { .. } => "auth",
            Error::UserCertExpired { .. } | Error::UserCertWrongPrincipal { .. } => "auth",
            Error::ServerClosed { .. } => "server",
            Error::Protocol { .. } => "protocol",
            Error::Channel(_)
            | Error::RequestRefused(_)
            | Error::SftpUnavailable(_)
            | Error::Forward(_)
            | Error::Closed => "channel",
        }
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
