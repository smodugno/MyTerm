//! The only URLs the updater handles: absolute `https://` URLs with a plain host, no user info, printable ASCII.
//! Parsed strictly so a hostile metadata file or redirect can't smuggle credentials, spaces or other schemes.

use std::fmt;

/// A validated `https://host[:port]/path[?query]` URL (the fragment is dropped: it is never sent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpsUrl {
    host: String,
    port: u16,
    /// Path and query as sent on the request line; always starts with `/`.
    target: String,
}

/// Longest URL accepted anywhere.
pub const URL_MAX: usize = 2048;

impl HttpsUrl {
    /// Parses an absolute HTTPS URL. Hosts are lower-cased; `:443` is the default port.
    pub fn parse(s: &str) -> Result<HttpsUrl, String> {
        if s.len() > URL_MAX {
            return Err("URL is too long".into());
        }
        if s.bytes().any(|b| !(0x21..=0x7e).contains(&b)) {
            return Err("URL has spaces, control or non-ASCII characters".into());
        }
        let rest = s
            .get(..8)
            .filter(|p| p.eq_ignore_ascii_case("https://"))
            .map(|_| &s[8..])
            .ok_or("only https:// URLs are allowed")?;
        let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (authority, tail) = rest.split_at(end);
        if authority.contains('@') {
            return Err("URL must not carry a user name or password".into());
        }
        let (host, port) = split_host_port(authority)?;
        let tail = tail.split('#').next().unwrap_or("");
        let target = if tail.is_empty() {
            "/".to_string()
        } else if tail.starts_with('?') {
            format!("/{tail}")
        } else {
            tail.to_string()
        };
        Ok(HttpsUrl { host, port, target })
    }

    /// Resolves a `Location` header against this URL (absolute https URLs and absolute paths only).
    pub fn join(&self, location: &str) -> Result<HttpsUrl, String> {
        if location.starts_with('/') && !location.starts_with("//") {
            let port = if self.port == 443 {
                String::new()
            } else {
                format!(":{}", self.port)
            };
            return HttpsUrl::parse(&format!("https://{}{port}{location}", self.host_for_url()));
        }
        HttpsUrl::parse(location)
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// The request target (path and query).
    pub fn target(&self) -> &str {
        &self.target
    }

    pub fn has_query(&self) -> bool {
        self.target.contains('?')
    }

    /// The last path segment (`myterm_1.3.0_amd64.deb`), for file names and the notify-only command. Only
    /// `[A-Za-z0-9._+-]`, not starting with `.` or `-`: the name becomes a path in staging and a word in a shell
    /// command the user copies, so no separator, drive colon, quote or shell character can come through.
    pub fn file_name(&self) -> Option<&str> {
        let path = self.target.split('?').next().unwrap_or("");
        path.rsplit('/').next().filter(|n| safe_file_name(n))
    }

    /// `Host` header value.
    pub fn host_header(&self) -> String {
        if self.port == 443 {
            self.host_for_url()
        } else {
            format!("{}:{}", self.host_for_url(), self.port)
        }
    }

    fn host_for_url(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        }
    }
}

impl fmt::Display for HttpsUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "https://{}{}", self.host_header(), self.target)
    }
}

/// A file name the updater writes or shows: `[A-Za-z0-9._+-]{1,128}`, not starting with `.` or `-`.
pub fn safe_file_name(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 128
        && !n.starts_with(['.', '-'])
        && n.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b'-'))
}

fn split_host_port(authority: &str) -> Result<(String, u16), String> {
    let mut v6 = false;
    let (host, port) = if let Some(rest) = authority.strip_prefix('[') {
        let (h, after) = rest.split_once(']').ok_or("unclosed IPv6 address")?;
        h.parse::<std::net::Ipv6Addr>()
            .map_err(|_| "invalid IPv6 address".to_string())?;
        if !after.is_empty() && !after.starts_with(':') {
            return Err("invalid characters after an IPv6 address".into());
        }
        v6 = true;
        (h.to_string(), after.strip_prefix(':'))
    } else {
        match authority.rsplit_once(':') {
            Some((h, p)) => (h.to_string(), Some(p)),
            None => (authority.to_string(), None),
        }
    };
    let port = match port {
        None => 443,
        Some(p) => p
            .parse::<u16>()
            .ok()
            .filter(|p| *p != 0)
            .ok_or("invalid port")?,
    };
    let host = host.to_ascii_lowercase();
    let label_ok = |l: &str| {
        !l.is_empty()
            && l.len() <= 63
            && !l.starts_with('-')
            && !l.ends_with('-')
            && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    };
    // Only a bracketed IPv6 literal may contain ':' (`https://a:b:443/` is not host `a:b`).
    let ok = v6 || (host.len() <= 253 && host.split('.').all(label_ok));
    if !ok {
        return Err("invalid host name".into());
    }
    Ok((host, port))
}

/// Whether `host` is allowed by `allow`: an exact name, or `*.suffix` for any sub-domain of `suffix`.
pub fn host_allowed(host: &str, allow: &[String]) -> bool {
    let host = host.to_ascii_lowercase();
    allow.iter().any(|a| match a.strip_prefix("*.") {
        Some(suffix) => host.len() > suffix.len() + 1 && host.ends_with(&format!(".{suffix}")),
        None => host == a.to_ascii_lowercase(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_https_urls_strictly() {
        let u = HttpsUrl::parse(
            "https://GitHub.com/smodugno/MyTerm/releases/latest/download/latest.json",
        )
        .expect("url");
        assert_eq!(u.host(), "github.com");
        assert_eq!(u.port(), 443);
        assert_eq!(
            u.target(),
            "/smodugno/MyTerm/releases/latest/download/latest.json"
        );
        assert_eq!(u.file_name(), Some("latest.json"));
        assert!(!u.has_query());
        let m = HttpsUrl::parse("https://mirror.corp.test:8443/MyTerm/latest.json#x").expect("m");
        assert_eq!((m.host(), m.port()), ("mirror.corp.test", 8443));
        assert_eq!(m.target(), "/MyTerm/latest.json", "fragment dropped");
        assert_eq!(m.host_header(), "mirror.corp.test:8443");
        let v6 = HttpsUrl::parse("https://[::1]:9000/x").expect("v6");
        assert_eq!(v6.to_string(), "https://[::1]:9000/x");
        for bad in [
            "http://github.com/x",
            "ftp://github.com/x",
            "https://user:pw@github.com/x",
            "https://github.com/a b",
            "https://git hub.com/",
            "https://github.com:0/",
            "https://github.com:99999/",
            "https://-bad.com/",
            "https://exa_mple.com/",
            "https://github.com/\u{e9}",
            "https:/github.com",
            "https://a:b:443/x",
            "https://[::1]x/",
            "",
        ] {
            assert!(HttpsUrl::parse(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn file_names_are_limited_to_plain_characters() {
        let name = |u: &str| {
            HttpsUrl::parse(u)
                .expect("url")
                .file_name()
                .map(str::to_string)
        };
        assert_eq!(
            name("https://h.test/d/myterm_1.3.0_amd64.deb").as_deref(),
            Some("myterm_1.3.0_amd64.deb")
        );
        assert_eq!(
            name("https://h.test/d/MyTerm-1.3.0+b1-x86_64.AppImage").as_deref(),
            Some("MyTerm-1.3.0+b1-x86_64.AppImage")
        );
        for bad in [
            "https://h.test/d/..%5C..%5Cx",
            "https://h.test/d/a\\b.zip",
            "https://h.test/d/c:x.msi",
            "https://h.test/d/x;rm.deb",
            "https://h.test/d/$(id).deb",
            "https://h.test/d/`id`.deb",
            "https://h.test/d/.hidden",
            "https://h.test/d/-rf.deb",
            "https://h.test/d/",
        ] {
            assert_eq!(name(bad), None, "{bad}");
        }
    }

    #[test]
    fn redirect_locations_resolve_against_the_current_url() {
        let u = HttpsUrl::parse("https://github.com:4443/a/b").expect("u");
        assert_eq!(
            u.join("/c?x=1").expect("abs path").to_string(),
            "https://github.com:4443/c?x=1"
        );
        assert_eq!(
            u.join("https://release-assets.githubusercontent.com/d")
                .expect("abs")
                .host(),
            "release-assets.githubusercontent.com"
        );
        assert!(u.join("//evil.example/x").is_err(), "scheme-relative");
        assert!(u.join("http://evil.example/x").is_err());
        assert!(u.join("relative/path").is_err());
    }

    #[test]
    fn allow_list_matches_exact_hosts_and_wildcard_subdomains() {
        let allow = vec![
            "github.com".to_string(),
            "*.githubusercontent.com".to_string(),
        ];
        assert!(host_allowed("github.com", &allow));
        assert!(host_allowed("GitHub.com", &allow));
        assert!(host_allowed("release-assets.githubusercontent.com", &allow));
        assert!(!host_allowed("githubusercontent.com", &allow));
        assert!(!host_allowed("evilgithub.com", &allow));
        assert!(!host_allowed("github.com.evil.example", &allow));
        assert!(!host_allowed("x.evilgithubusercontent.com", &allow));
    }
}
