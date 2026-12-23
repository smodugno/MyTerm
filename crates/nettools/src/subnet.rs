//! IPv4/IPv6 subnet calculator (pure, no network). Computes network address, broadcast,
//! prefix length, host range, and number of hosts.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subnet {
    pub network: IpAddr,
    pub broadcast: Option<IpAddr>,
    pub prefix: u8,
    pub host_count: u128,
}

/// Parse "ip/prefix" or "ip mask" and compute subnet info. Returns Err on invalid input.
pub fn calculate(input: &str) -> Result<Subnet, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("empty input".into());
    }
    let (ip_str, prefix) = if let Some((a, b)) = input.split_once('/') {
        (
            a.trim(),
            b.trim()
                .parse::<u8>()
                .map_err(|_| "bad prefix".to_string())?,
        )
    } else {
        return Err("expected ip/prefix (e.g. 192.168.1.0/24)".into());
    };
    let ip: IpAddr = ip_str.parse().map_err(|_| "bad ip".to_string())?;
    match ip {
        IpAddr::V4(v4) => {
            if prefix > 32 {
                return Err("prefix > 32".into());
            }
            let mask: u32 = if prefix == 0 {
                0
            } else {
                !0u32 << (32 - prefix)
            };
            let net_u32 = u32::from(v4) & mask;
            let network = IpAddr::V4(Ipv4Addr::from(net_u32));
            let broadcast = if prefix == 32 {
                None
            } else {
                Some(IpAddr::V4(Ipv4Addr::from(net_u32 | !mask)))
            };
            let host_count = if prefix >= 31 {
                0u128
            } else {
                (1u128 << (32 - prefix)) - 2
            };
            Ok(Subnet {
                network,
                broadcast,
                prefix,
                host_count,
            })
        }
        IpAddr::V6(v6) => {
            if prefix > 128 {
                return Err("prefix > 128".into());
            }
            let v6u: u128 = u128::from(v6);
            let mask: u128 = if prefix == 0 {
                0
            } else {
                !0u128 << (128 - prefix)
            };
            let net = v6u & mask;
            let network = IpAddr::V6(Ipv6Addr::from(net));
            let host_count = if prefix == 128 {
                0u128
            } else {
                (1u128 << (128 - prefix)).saturating_sub(2)
            };
            Ok(Subnet {
                network,
                broadcast: None,
                prefix,
                host_count,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv4_basic() {
        let s = calculate("192.168.1.10/24").unwrap();
        assert_eq!(s.network, "192.168.1.0".parse::<IpAddr>().unwrap());
        assert_eq!(
            s.broadcast,
            Some("192.168.1.255".parse::<IpAddr>().unwrap())
        );
        assert_eq!(s.host_count, 254);
    }

    #[test]
    fn ipv4_32() {
        let s = calculate("10.0.0.1/32").unwrap();
        assert_eq!(s.network, "10.0.0.1".parse::<IpAddr>().unwrap());
        assert_eq!(s.broadcast, None);
        assert_eq!(s.host_count, 0);
    }

    #[test]
    fn ipv6_basic() {
        let s = calculate("2001:db8::1/64").unwrap();
        assert_eq!(s.network, "2001:db8::".parse::<IpAddr>().unwrap());
        assert_eq!(s.prefix, 64);
    }

    #[test]
    fn invalid() {
        assert!(calculate("foo").is_err());
        assert!(calculate("1.2.3.4/33").is_err());
        assert!(calculate("").is_err());
    }
}
