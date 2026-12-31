//! Where a server of ours is reached: the one reading of its URL. A server is reached over TLS; plain http is for a server on this
//! machine alone, so no proof, session or definitions file crosses a network in the clear.

use crate::Failure;
use crate::http::unanswered::{Broken, Served, Unreached};
use std::fmt;
use std::net::Ipv4Addr;

/// What an address over TLS starts with.
const SECURED: &str = "https://";
/// What an address on this machine may start with.
const PLAIN: &str = "http://";
/// The port of an address over TLS that names none.
const SECURED_PORT: u16 = 443;
/// The name of this machine.
const THIS_MACHINE: &str = "localhost";

/// How a server is spoken to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scheme {
    /// Over TLS.
    Secured,
    /// In the clear, to a server on this machine.
    Plain,
}

/// A server's scheme, host and port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    pub(super) scheme: Scheme,
    pub(super) host: String,
    pub(super) port: u16,
}

/// The port `text` writes.
fn port_of(text: &str) -> Result<u16, Failure> {
    text.parse::<u16>().map_err(|_not_a_port| Failure::Usage)
}

/// Whether `host` is this machine: its own name, or an address of its loopback.
fn is_this_machine(host: &str) -> bool {
    host == THIS_MACHINE || host.parse::<Ipv4Addr>().is_ok_and(|address| address.is_loopback())
}

impl Address {
    /// The address of the server `served` that `url` writes: `https://host`, `https://host:port`, or `http://host:port` on this machine.
    ///
    /// # Errors
    /// `Usage` for a text of neither form; `FrontUnreached` (`NotSecured`) for plain http to another machine.
    pub(crate) fn parse(url: &str, served: Served) -> Result<Self, Failure> {
        let given = url.trim_end_matches('/');
        if let Some(rest) = given.strip_prefix(SECURED) {
            let (host, port) = match rest.rsplit_once(':') {
                Some((host, port)) => (host, port_of(port)?),
                None => (rest, SECURED_PORT),
            };
            Self::of(Scheme::Secured, host, port)
        } else if let Some(rest) = given.strip_prefix(PLAIN) {
            let (host, port) = rest.rsplit_once(':').ok_or(Failure::Usage)?;
            let address = Self::of(Scheme::Plain, host, port_of(port)?)?;
            if is_this_machine(host) { Ok(address) } else { Err(Failure::FrontUnreached(Unreached { served, broken: Broken::NotSecured })) }
        } else {
            Err(Failure::Usage)
        }
    }

    /// The address of its parts, its host held to the characters a host is written with, so it is safe in a request's head.
    fn of(scheme: Scheme, host: &str, port: u16) -> Result<Self, Failure> {
        let written = !host.is_empty() && host.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'.');
        if written { Ok(Self { scheme, host: String::from(host), port }) } else { Err(Failure::Usage) }
    }

    /// The host as a request's `host` header names it: its port left out when it is the scheme's own.
    pub(super) fn authority(&self) -> String {
        match (&self.scheme, self.port) {
            (Scheme::Secured, SECURED_PORT) => self.host.clone(),
            (Scheme::Secured | Scheme::Plain, port) => format!("{}:{port}", self.host),
        }
    }
}

impl fmt::Display for Address {
    /// The address as `parse` reads it back.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let scheme = match self.scheme {
            Scheme::Secured => SECURED,
            Scheme::Plain => PLAIN,
        };
        write!(f, "{scheme}{}", self.authority())
    }
}
