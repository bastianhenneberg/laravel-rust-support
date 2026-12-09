//! Whom a rate limit counts.

use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Whom a rate limit counts: an IPv4 address as it is, an IPv6 address by its /64.
///
/// Whoever has one IPv6 address has at least the /64 around it (RFC 4291 §2.5.1, RFC 6177) and can change addresses
/// inside it at will, so counting single addresses would give each new one a fresh budget. An IPv4 address written
/// as IPv6 (`::ffff:203.0.113.5`) counts as the IPv4 address.
///
/// ```
/// use std::net::IpAddr;
/// use laravel_rust_support::ClientKey;
///
/// let ip: IpAddr = "2001:db8:1:2:aaaa::1".parse()?;
/// assert_eq!(ClientKey::from(ip).to_string(), "2001:db8:1:2::/64");
///
/// let ip: IpAddr = "203.0.113.5".parse()?;
/// assert_eq!(format!("login:{}", ClientKey::from(ip)), "login:203.0.113.5");
/// # Ok::<(), std::net::AddrParseError>(())
/// ```
///
/// The key is written as Rust writes an address, the shortest way (`2001:db8::/64`); a package that counted by the
/// /64 with a key of its own before may have written it otherwise, so its limits start again once.
///
/// Pass the address the framework trusts, `request.ip()`, which already looks through the application's proxies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClientKey(IpAddr);

impl From<IpAddr> for ClientKey {
    fn from(ip: IpAddr) -> Self {
        match ip.to_canonical() {
            IpAddr::V6(ip) => Self(IpAddr::V6(Ipv6Addr::from_bits(ip.to_bits() & PREFIX_64))),
            ipv4 @ IpAddr::V4(_) => Self(ipv4),
        }
    }
}

impl From<Ipv4Addr> for ClientKey {
    fn from(ip: Ipv4Addr) -> Self {
        Self::from(IpAddr::V4(ip))
    }
}

impl From<Ipv6Addr> for ClientKey {
    fn from(ip: Ipv6Addr) -> Self {
        Self::from(IpAddr::V6(ip))
    }
}

/// The first 64 bits of an IPv6 address.
const PREFIX_64: u128 = !0 << 64;

impl fmt::Display for ClientKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            IpAddr::V4(ip) => write!(f, "{ip}"),
            IpAddr::V6(ip) => write!(f, "{ip}/64"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(ip: &str) -> String {
        let ip: IpAddr = ip.parse().unwrap();
        ClientKey::from(ip).to_string()
    }

    #[test]
    fn an_ipv4_address_counts_as_it_is() {
        assert_eq!(key("203.0.113.5"), "203.0.113.5");
        assert_eq!(key("::ffff:203.0.113.5"), "203.0.113.5");
    }

    #[test]
    fn an_ipv6_address_counts_by_its_64() {
        assert_eq!(key("2001:db8:1:2:aaaa:bbbb:cccc:dddd"), "2001:db8:1:2::/64");
        assert_eq!(key("2001:db8:0:0:1::1"), "2001:db8::/64");
        assert_eq!(key("::1"), "::/64");
    }

    #[test]
    fn addresses_in_one_64_share_a_key_and_the_next_64_does_not() {
        let one: IpAddr = "2001:db8:1:2::1".parse().unwrap();
        let other: IpAddr = "2001:db8:1:2:ffff:ffff:ffff:ffff".parse().unwrap();
        let next: IpAddr = "2001:db8:1:3::1".parse().unwrap();

        assert_eq!(ClientKey::from(one), ClientKey::from(other));
        assert_ne!(ClientKey::from(one), ClientKey::from(next));
    }

    #[test]
    fn a_v4_or_v6_address_gives_the_key_its_ip_addr_gives() {
        let v4 = Ipv4Addr::new(203, 0, 113, 5);
        let v6 = Ipv6Addr::new(0x2001, 0xdb8, 1, 2, 0xaaaa, 0, 0, 1);

        assert_eq!(ClientKey::from(v4), ClientKey::from(IpAddr::V4(v4)));
        assert_eq!(ClientKey::from(v6), ClientKey::from(IpAddr::V6(v6)));
    }
}
