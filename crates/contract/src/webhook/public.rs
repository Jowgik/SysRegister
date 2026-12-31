//! Judges whether an IP address is one the host may post to.

use crate::webhook::address::Address;
use crate::webhook::address_refused::AddressRefused;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

impl Address {
    /// `ip` judged as an address the host may post to: refused when it is loopback, private, link-local, unspecified, multicast or
    /// broadcast, an IPv4-mapped IPv6 address judged as its IPv4 address. The one home of the rule: `parse` judges a host that is an IP
    /// address with it, and the delivery's client must judge each address a name resolves to with it before connecting.
    ///
    /// # Errors
    /// `Loopback`, `Private`, `LinkLocal`, `Unspecified`, `Multicast` or `Broadcast`.
    pub const fn public(ip: IpAddr) -> Result<IpAddr, AddressRefused> {
        let judged = match ip {
            IpAddr::V4(four) => public_v4(four),
            IpAddr::V6(six) => match six.to_ipv4_mapped() {
                Some(four) => public_v4(four),
                None => public_v6(six),
            },
        };
        match judged {
            Ok(()) => Ok(ip),
            Err(refused) => Err(refused),
        }
    }
}

/// An IPv4 address judged.
const fn public_v4(four: Ipv4Addr) -> Result<(), AddressRefused> {
    if four.is_unspecified() {
        Err(AddressRefused::Unspecified)
    } else if four.is_loopback() {
        Err(AddressRefused::Loopback)
    } else if four.is_private() {
        Err(AddressRefused::Private)
    } else if four.is_link_local() {
        Err(AddressRefused::LinkLocal)
    } else if four.is_multicast() {
        Err(AddressRefused::Multicast)
    } else if four.is_broadcast() {
        Err(AddressRefused::Broadcast)
    } else {
        Ok(())
    }
}

/// The first 16 bits of `fc00::/7`, the unique local addresses, under `UNIQUE_LOCAL_MASK`.
const UNIQUE_LOCAL: u16 = 0xfc00;
/// The mask of `fc00::/7`'s first 16 bits.
const UNIQUE_LOCAL_MASK: u16 = 0xfe00;
/// The first 16 bits of `fe80::/10`, the link-local unicast addresses, under `LINK_LOCAL_MASK`.
const LINK_LOCAL: u16 = 0xfe80;
/// The mask of `fe80::/10`'s first 16 bits.
const LINK_LOCAL_MASK: u16 = 0xffc0;

/// An IPv6 address that is not IPv4-mapped judged.
const fn public_v6(six: Ipv6Addr) -> Result<(), AddressRefused> {
    let [first, ..] = six.segments();
    if six.is_unspecified() {
        Err(AddressRefused::Unspecified)
    } else if six.is_loopback() {
        Err(AddressRefused::Loopback)
    } else if first & UNIQUE_LOCAL_MASK == UNIQUE_LOCAL {
        Err(AddressRefused::Private)
    } else if first & LINK_LOCAL_MASK == LINK_LOCAL {
        Err(AddressRefused::LinkLocal)
    } else if six.is_multicast() {
        Err(AddressRefused::Multicast)
    } else {
        Ok(())
    }
}
