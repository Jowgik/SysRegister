//! Why an issuer's document was not read.

use contract::webhook::AddressRefused;
use hyper::http::uri::InvalidUri;
use rustls::pki_types::pem;
use std::io::ErrorKind;

/// Why an issuer's document was not read over https, each cause its own case. None holds the document, its address or a token, so a case
/// may be shown on the error stream; the wire is told `IssuerKeysUnread` alone.
#[derive(Debug)]
pub enum Unfetched {
    /// The deadline of one document passed before its last byte.
    TimedOut,
    /// The issuer's address is no URI of HTTP.
    Uri(InvalidUri),
    /// The issuer's address names no host, no path, or a host no certificate can name.
    Host,
    /// The issuer's name did not resolve.
    Unresolved(ErrorKind),
    /// An address the issuer's name resolves to is not public.
    Address(AddressRefused),
    /// The operating system's root certificates could not be read.
    RootsUnread(pem::Error),
    /// The operating system's root certificates hold none that TLS can use.
    NoRoots,
    /// The TLS configuration did not build.
    Config(rustls::Error),
    /// No address of the issuer took a connection.
    Unreached(ErrorKind),
    /// The TLS handshake failed.
    Handshake(ErrorKind),
    /// The request could not be written as HTTP.
    Request(hyper::http::Error),
    /// The connection failed before the document was read whole.
    Exchange(hyper::Error),
    /// The issuer answered this status, which is not 200.
    Status(u16),
    /// The document is longer than the server reads.
    TooLong,
}
