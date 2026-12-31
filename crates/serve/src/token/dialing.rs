//! A TLS connection to an issuer's host.

use super::unfetched::Unfetched;
use contract::webhook::Address;
use contract::webhook::address::Host;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{ClientConfig, RootCertStore};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;

/// The port of an https address that names none.
const HTTPS_PORT: u16 = 443;

/// The operating system's root certificates, as one PEM file.
#[cfg(target_os = "macos")]
const ROOTS: &str = "/etc/ssl/cert.pem";
/// The operating system's root certificates, as one PEM file.
#[cfg(not(target_os = "macos"))]
const ROOTS: &str = "/etc/ssl/certs/ca-certificates.crt";

/// A TLS connection to the host of `address` on `port`, its certificate held to the operating system's roots and the host's name. Every
/// address the name resolves to is judged public before any is connected to, and only a judged one is (`webhook::Address`), so a name that
/// resolves inside our own network is never reached.
///
/// # Errors
/// `Unresolved` for a name that does not resolve, `Host` for one no certificate can name, `Address` for an address that is not public,
/// `Unreached` for a host not reached, `Handshake` for a certificate that does not hold; `RootsUnread`, `NoRoots` or `Config` when TLS
/// itself could not be made.
pub(super) async fn dialed(address: &Address, port: Option<u16>) -> Result<TlsStream<TcpStream>, Unfetched> {
    let port = match port {
        Some(named) => named,
        None => HTTPS_PORT,
    };
    let (name, sockets) = match address.host() {
        Host::Ip(ip) => (ServerName::IpAddress((*ip).into()), vec![SocketAddr::new(*ip, port)]),
        Host::Name(host) => {
            let resolved = tokio::net::lookup_host((host.as_str(), port)).await.map_err(|failed| Unfetched::Unresolved(failed.kind()))?;
            (ServerName::try_from(host.clone()).map_err(|_unnamed| Unfetched::Host)?, resolved.collect())
        }
    };
    for socket in &sockets {
        let _public = Address::public(socket.ip()).map_err(Unfetched::Address)?;
    }
    let config = ClientConfig::builder_with_provider(Arc::new(rustls_graviola::default_provider()))
        .with_safe_default_protocol_versions()
        .map_err(Unfetched::Config)?
        .with_root_certificates(roots()?)
        .with_no_client_auth();
    let stream = TcpStream::connect(sockets.as_slice()).await.map_err(|failed| Unfetched::Unreached(failed.kind()))?;
    TlsConnector::from(Arc::new(config)).connect(name, stream).await.map_err(|failed| Unfetched::Handshake(failed.kind()))
}

/// The operating system's roots. A certificate of the file that is no root is passed, as an operating system's own file may hold one; a
/// file with none is refused.
fn roots() -> Result<RootCertStore, Unfetched> {
    let mut certificates = Vec::new();
    for certificate in CertificateDer::pem_file_iter(ROOTS).map_err(Unfetched::RootsUnread)? {
        certificates.push(certificate.map_err(Unfetched::RootsUnread)?);
    }
    let mut store = RootCertStore::empty();
    let (added, _passed) = store.add_parsable_certificates(certificates);
    if added == 0 { Err(Unfetched::NoRoots) } else { Ok(store) }
}
