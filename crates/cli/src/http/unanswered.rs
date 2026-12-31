//! Why a server gave no answer to act on: it was not reached, its reply was not read, or it refused. Each names the server called, so
//! one code (`Failure`) says what went wrong and its data says where.

use serde_json::Value;
use std::fmt;
use std::io::{Error, ErrorKind};

/// The server a request was for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Served {
    /// A front: the engine's, or a product's own.
    Front,
    /// The console.
    Console,
}

impl fmt::Display for Served {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Front => "front",
            Self::Console => "console",
        })
    }
}

/// Why an exchange with a server failed.
#[derive(Debug)]
pub enum Broken {
    /// The address is plain http to another machine, which is never spoken to.
    NotSecured,
    /// The server kept silent past the limits of `Address::exchanged`.
    Silent,
    /// The connection, its TLS or the exchange failed: what the system or TLS said.
    Exchange(Error),
    /// The operating system gave no root certificate to hold the server's to.
    NoRoots,
    /// The TLS client could not be made.
    Unmade(rustls::Error),
    /// The host is one no certificate can name.
    Unnamed,
}

impl From<Error> for Broken {
    /// A socket whose time ran out says `WouldBlock` on Linux and `TimedOut` elsewhere: both are the server's silence.
    fn from(why: Error) -> Self {
        if matches!(why.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) { Self::Silent } else { Self::Exchange(why) }
    }
}

impl fmt::Display for Broken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotSecured => f.write_str("plain http reaches this machine only; name it by https://"),
            Self::Silent => f.write_str("it kept silent past the time a request is given"),
            Self::Exchange(why) => write!(f, "{why}"),
            Self::NoRoots => f.write_str("the operating system gave no root certificate"),
            Self::Unmade(why) => write!(f, "the TLS client could not be made: {why}"),
            Self::Unnamed => f.write_str("its host is one no certificate can name"),
        }
    }
}

/// A server that was not reached, or the exchange with it cut.
#[derive(Debug)]
pub struct Unreached {
    /// The server.
    pub(crate) served: Served,
    /// Why.
    pub(crate) broken: Broken,
}

/// How a reply is not one to read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum How {
    /// It is not a whole HTTP reply.
    Cut,
    /// Its body is not JSON; its status.
    NotJson(u16),
    /// Its JSON is not what the route answers; its status.
    OfNoRoute(u16),
}

/// A reply that was not read. It holds no part of the reply: one may carry a secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Illegible {
    /// The server that sent it.
    pub(crate) served: Served,
    /// How it is not one to read.
    pub(crate) how: How,
}

impl fmt::Display for Illegible {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { served, how } = self;
        match how {
            How::Cut => write!(f, "the {served}'s reply is not a whole HTTP reply"),
            How::NotJson(status) => write!(f, "the {served}'s reply (HTTP {status}) is not JSON"),
            How::OfNoRoute(status) => write!(f, "the {served}'s reply (HTTP {status}) is not the JSON its route answers"),
        }
    }
}

/// A server's refusal of a request.
#[derive(Debug, Clone, PartialEq)]
pub struct Refusing {
    /// The server.
    pub(crate) served: Served,
    /// Its reply, with its own code or word.
    pub(crate) reply: Value,
}
