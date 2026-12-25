//! Welche Adressen geladen werden dürfen.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs};
use url::Url;

#[derive(Debug, thiserror::Error)]
pub enum AddressError {
    #[error("{0:?} ist keine gültige Adresse, sie muss mit http:// oder https:// beginnen")]
    Invalid(String),
    #[error("Zugangsdaten in der Adresse werden nicht unterstützt")]
    Credentials,
    #[error("{0} ist nicht erreichbar oder unbekannt")]
    Unresolved(String),
    #[error("{0} ist eine lokale oder private Adresse, dafür --allow-local angeben")]
    Local(String),
}

/// Entscheidet, ob eine IP-Adresse erreichbar sein darf.
pub type Policy = fn(IpAddr) -> bool;

pub fn parse(text: &str) -> Result<Url, AddressError> {
    let url = Url::parse(text).map_err(|_| AddressError::Invalid(text.to_owned()))?;
    if !matches!(url.scheme(), "http" | "https") || url.host().is_none() {
        return Err(AddressError::Invalid(text.to_owned()));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(AddressError::Credentials);
    }
    Ok(url)
}

/// Löst den Namen auf und lehnt ab, wenn eine der Adressen nicht öffentlich ist.
pub fn require_public(url: &Url) -> Result<(), AddressError> {
    let host = url.host_str().unwrap_or_default().to_owned();
    let addresses: Vec<IpAddr> = match url.host() {
        Some(url::Host::Ipv4(ip)) => vec![ip.into()],
        Some(url::Host::Ipv6(ip)) => vec![ip.into()],
        _ => (host.as_str(), url.port_or_known_default().unwrap_or(443))
            .to_socket_addrs()
            .map_err(|_| AddressError::Unresolved(host.clone()))?
            .map(|address| address.ip())
            .collect(),
    };
    if addresses.is_empty() {
        Err(AddressError::Unresolved(host))
    } else if addresses.into_iter().all(is_public) {
        Ok(())
    } else {
        Err(AddressError::Local(host))
    }
}

pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => is_public_v6(ip),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_documentation()
        || a == 0
        || a >= 224
        // Netz des Providers (RFC 6598), Protokollzwecke, Messnetze
        || (a == 100 && (64..128).contains(&b))
        || (a == 192 && b == 0 && c == 0)
        || (a == 198 && (18..20).contains(&b)))
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    let s = ip.segments();
    // Eingebettete IPv4-Adressen: ::ffff:a.b.c.d, 64:ff9b::a.b.c.d (NAT64), 2002:aabb:ccdd:: (6to4)
    let embedded = |high: u16, low: u16| {
        let ([a, b], [c, d]) = (high.to_be_bytes(), low.to_be_bytes());
        is_public_v4(Ipv4Addr::new(a, b, c, d))
    };
    if s[..5] == [0; 5] && s[5] == 0xffff {
        return embedded(s[6], s[7]);
    }
    if s[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
        return embedded(s[6], s[7]);
    }
    if s[0] == 0x2002 {
        return embedded(s[1], s[2]);
    }
    // Öffentlich vergeben ist nur 2000::/3, darin sind 2001:db8:: und 2001::/32 (Teredo) ausgenommen.
    (s[0] & 0xe000) == 0x2000 && !(s[0] == 0x2001 && matches!(s[1], 0 | 0x0db8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_addresses_are_accepted() {
        assert!(parse("https://example.com/a?b=c").is_ok());
        for bad in [
            "file:///etc/passwd",
            "example.com",
            "ftp://x.de",
            "javascript:1",
            "",
            "chrome://x",
        ] {
            assert!(matches!(parse(bad), Err(AddressError::Invalid(_))), "{bad}");
        }
        assert!(matches!(
            parse("https://user:pw@example.com"),
            Err(AddressError::Credentials)
        ));
    }

    #[test]
    fn local_addresses_are_not_public() {
        for local in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "224.0.0.1",
            "255.255.255.255",
            "::1",
            "::",
            "fe80::1",
            "fd00::1",
            "ff02::1",
            "::ffff:127.0.0.1",
            "64:ff9b::a00:1",
            "2002:7f00:1::",
            "::127.0.0.1",
        ] {
            assert!(!is_public(local.parse().unwrap()), "{local}");
        }
        for public in [
            "1.1.1.1",
            "93.184.216.34",
            "2606:4700::1111",
            "::ffff:1.1.1.1",
        ] {
            assert!(is_public(public.parse().unwrap()), "{public}");
        }
    }

    #[test]
    fn unusual_spellings_of_localhost_are_recognized() {
        for url in [
            "http://127.1/",
            "http://2130706433/",
            "http://0x7f.1/",
            "http://localhost/",
            "http://[::1]/",
        ] {
            let url = parse(url).unwrap();
            assert!(
                matches!(require_public(&url), Err(AddressError::Local(_))),
                "{url}"
            );
        }
    }
}
