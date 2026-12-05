use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub enum PeerAddress {
    Id(String),
    Ipv4(Ipv4Addr),
    Ipv6(Ipv6Addr),
}

pub fn parse_peer(input: &str) -> PeerAddress {
    // Try IPv6 first (contains ':' but is not an IPv4 address)
    if input.contains(':') {
        if let Ok(addr) = input.parse::<Ipv6Addr>() {
            return PeerAddress::Ipv6(addr);
        }
    }

    // Try IPv4
    if let Ok(addr) = input.parse::<Ipv4Addr>() {
        return PeerAddress::Ipv4(addr);
    }

    PeerAddress::Id(input.to_string())
}

/// Parse a `host:port` or bare IPv4/IPv6 string into a `std::net::IpAddr`.
/// Returns None if the input is not a recognizable IP address (i.e. it's an ID).
pub fn parse_ip(input: &str) -> Option<IpAddr> {
    if let Ok(addr) = input.parse::<Ipv6Addr>() {
        return Some(IpAddr::V6(addr));
    }
    if let Ok(addr) = input.parse::<Ipv4Addr>() {
        return Some(IpAddr::V4(addr));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ipv6() {
        match parse_peer("::1") {
            PeerAddress::Ipv6(addr) => assert_eq!(addr.to_string(), "::1"),
            _ => panic!("Expected IPv6"),
        }

        match parse_peer("2001:db8::1") {
            PeerAddress::Ipv6(addr) => assert_eq!(addr.to_string(), "2001:db8::1"),
            _ => panic!("Expected IPv6"),
        }
    }

    #[test]
    fn test_parse_ipv4() {
        match parse_peer("1.2.3.4") {
            PeerAddress::Ipv4(addr) => assert_eq!(addr.to_string(), "1.2.3.4"),
            _ => panic!("Expected IPv4"),
        }

        match parse_peer("192.168.1.100") {
            PeerAddress::Ipv4(addr) => assert_eq!(addr.to_string(), "192.168.1.100"),
            _ => panic!("Expected IPv4"),
        }
    }

    #[test]
    fn test_parse_id() {
        match parse_peer("alice") {
            PeerAddress::Id(id) => assert_eq!(id, "alice"),
            _ => panic!("Expected ID"),
        }

        match parse_peer("user123") {
            PeerAddress::Id(id) => assert_eq!(id, "user123"),
            _ => panic!("Expected ID"),
        }
    }

    #[test]
    fn test_parse_ip() {
        assert_eq!(
            parse_ip("1.2.3.4"),
            Some(IpAddr::V4("1.2.3.4".parse().unwrap()))
        );
        assert_eq!(parse_ip("::1"), Some(IpAddr::V6("::1".parse().unwrap())));
        assert_eq!(parse_ip("alice"), None);
    }
}
