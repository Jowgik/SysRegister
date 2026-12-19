//! Reads an endpoint's address from its text.

use crate::webhook::address::{Address, Host};
use crate::webhook::address_refused::AddressRefused;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// The scheme an endpoint's address must name: deliveries go over TLS only.
const HTTPS: &str = "https";

/// What separates an address's scheme from its authority.
const SCHEME_END: &str = "://";

impl Address {
    /// `text` as an endpoint's address.
    ///
    /// # Errors
    /// `Character` for a character that is not visible ASCII or is a backslash; `NotHttps`; `UserInfo`; `HostEmpty`; `HostCharacter`;
    /// `PortMalformed`; `Ipv6Malformed`; `NumericHostNotDotted`; and `public`'s refusals for a host that is an IP address.
    pub fn parse(text: &str) -> Result<Self, AddressRefused> {
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_graphic() && byte != b'\\') {
            return Err(AddressRefused::Character);
        }
        let (scheme, rest) = text.split_once(SCHEME_END).ok_or(AddressRefused::NotHttps)?;
        if !scheme.eq_ignore_ascii_case(HTTPS) {
            return Err(AddressRefused::NotHttps);
        }
        let authority = rest.split(['/', '?', '#']).next().ok_or(AddressRefused::HostEmpty)?;
        if authority.contains('@') {
            return Err(AddressRefused::UserInfo);
        }
        let host = match authority.strip_prefix('[') {
            Some(bracketed) => {
                let (inside, after) = bracketed.split_once(']').ok_or(AddressRefused::Ipv6Malformed)?;
                let ip: Ipv6Addr = inside.parse().map_err(|_malformed| AddressRefused::Ipv6Malformed)?;
                if !after.is_empty() {
                    let _port = port(after.strip_prefix(':').ok_or(AddressRefused::PortMalformed)?)?;
                }
                Host::Ip(Self::public(IpAddr::V6(ip))?)
            }
            None => {
                let host = match authority.rsplit_once(':') {
                    Some((host, number)) => {
                        let _port = port(number)?;
                        host
                    }
                    None => authority,
                };
                named(host)?
            }
        };
        Ok(Self { text: String::from(text), host })
    }
}

/// A port judged: a whole number from 1 to 65535.
fn port(number: &str) -> Result<u16, AddressRefused> {
    if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(AddressRefused::PortMalformed);
    }
    match number.parse::<u16>() {
        Ok(0) => Err(AddressRefused::PortMalformed),
        Ok(port) => Ok(port),
        Err(_beyond) => Err(AddressRefused::PortMalformed),
    }
}

/// A host outside brackets judged: letters, digits, dots and hyphens; an IPv4 address judged by `Address::public`; a name whose last
/// label is a number refused, since a parser may read it as an IPv4 address.
fn named(host: &str) -> Result<Host, AddressRefused> {
    if host.is_empty() {
        return Err(AddressRefused::HostEmpty);
    }
    if !host.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-') {
        return Err(AddressRefused::HostCharacter);
    }
    if let Ok(four) = host.parse::<Ipv4Addr>() {
        return Ok(Host::Ip(Address::public(IpAddr::V4(four))?));
    }
    let trimmed = match host.strip_suffix('.') {
        Some(without) => without,
        None => host,
    };
    let last = trimmed.rsplit('.').next().ok_or(AddressRefused::HostEmpty)?;
    let hexadecimal = last.get(..2).is_some_and(|start| start.eq_ignore_ascii_case("0x"));
    if hexadecimal || (!last.is_empty() && last.bytes().all(|byte| byte.is_ascii_digit())) {
        return Err(AddressRefused::NumericHostNotDotted);
    }
    Ok(Host::Name(String::from(host)))
}
