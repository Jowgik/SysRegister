//! Is an endpoint's address.

use std::net::IpAddr;

/// An endpoint's address, the one typed form of a webhook's URL (ADR 0014; founder, 2026-12-17: "fix the security hole too"): parsed
/// once, by `parse`, so no address the host would post to inside its own box or network is ever registered. It is `https`, names no
/// user, its host is letters, digits, dots and hyphens or an IPv6 address in brackets, its port is from 1 to 65535, and a host that is
/// an IP address is public (`public`).
///
/// A host that is a name is judged only when it is resolved: the delivery's client, when it exists, must judge every address the name
/// resolves to with `Address::public` before it connects, connect only to an address it judged, and follow no redirect, so a name that
/// resolves to a loopback, private or link-local address is refused as an IP host is. `public` is the one home of the rule; no second
/// copy of it is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    pub(super) text: String,
    pub(super) host: Host,
}

/// The host of an endpoint's address, as `Address::parse` read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Host {
    /// A name, judged only once it is resolved (`Address::public` on each address it resolves to).
    Name(String),
    /// An IP address, judged public when it was parsed.
    Ip(IpAddr),
}

impl Address {
    /// The host deliveries go to: a name the delivery's client resolves and judges each address of, or an IP address judged public.
    #[must_use]
    pub const fn host(&self) -> &Host {
        &self.host
    }

    /// The address as it was registered.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The address's text, as the store's line holds it.
    #[must_use]
    pub fn into_text(self) -> String {
        self.text
    }
}
