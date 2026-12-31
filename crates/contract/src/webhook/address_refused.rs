//! Is why an endpoint's address was refused.

/// Why an endpoint's address was refused (`Address::parse`, `Address::public`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressRefused {
    /// A character is not visible ASCII, or is a backslash, which parsers read apart.
    Character,
    /// The scheme is not `https`.
    NotHttps,
    /// The authority names a user (`user@host`).
    UserInfo,
    /// The authority names no host.
    HostEmpty,
    /// The host holds a character outside letters, digits, dots and hyphens.
    HostCharacter,
    /// The port is not a whole number from 1 to 65535.
    PortMalformed,
    /// The host in brackets is not an IPv6 address.
    Ipv6Malformed,
    /// The host's last label is a number, yet the host is not four decimal numbers apart by dots: a parser may read it as an IPv4 address
    /// written another way (`2130706433`, `0x7f.1`, `0177.0.0.1`).
    NumericHostNotDotted,
    /// The address is a loopback address (127.0.0.0/8, `::1`).
    Loopback,
    /// The address is a private address (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, `fc00::/7`).
    Private,
    /// The address is a link-local address (169.254.0.0/16, `fe80::/10`).
    LinkLocal,
    /// The address is unspecified (0.0.0.0, ::).
    Unspecified,
    /// The address is a multicast address (224.0.0.0/4, `ff00::/8`).
    Multicast,
    /// The address is the broadcast address (255.255.255.255).
    Broadcast,
}

impl AddressRefused {
    /// The word a refusal's cause shows for it.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Character => "character",
            Self::NotHttps => "not_https",
            Self::UserInfo => "user_info",
            Self::HostEmpty => "host_empty",
            Self::HostCharacter => "host_character",
            Self::PortMalformed => "port_malformed",
            Self::Ipv6Malformed => "ipv6_malformed",
            Self::NumericHostNotDotted => "numeric_host_not_dotted",
            Self::Loopback => "loopback",
            Self::Private => "private",
            Self::LinkLocal => "link_local",
            Self::Unspecified => "unspecified",
            Self::Multicast => "multicast",
            Self::Broadcast => "broadcast",
        }
    }
}
