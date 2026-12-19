//! A TLS connection to an issuer's host.

use contract::refusal::Refusal;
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
/// `IssuerKeysUnread` for a name that does not resolve, an address that is not public, a host not reached, or a certificate that does not
/// hold.
pub(super) async fn dialed(address: &Address, port: Option<u16>) -> Result<TlsStream<TcpStream>, Refusal> {
    let port = match port {
        Some(named) => named,
        None => HTTPS_PORT,
    };
    let (name, sockets) = match address.host() {
        Host::Ip(ip) => (ServerName::IpAddress((*ip).into()), vec![SocketAddr::new(*ip, port)]),
        Host::Name(host) => {
            let resolved = tokio::net::lookup_host((host.as_str(), port)).await.map_err(|_unresolved| Refusal::IssuerKeysUnread)?;
            (ServerName::try_from(host.clone()).map_err(|_unnamed| Refusal::IssuerKeysUnread)?, resolved.collect())
        }
    };
    for socket in &sockets {
        let _public = Address::public(socket.ip()).map_err(|_inside| Refusal::IssuerKeysUnread)?;
    }
    let config = ClientConfig::builder_with_provider(Arc::new(rustls_graviola::default_provider()))
        .with_safe_default_protocol_versions()
        .map_err(|_unconfigured| Refusal::IssuerKeysUnread)?
        .with_root_certificates(roots()?)
        .with_no_client_auth();
    let stream = TcpStream::connect(sockets.as_slice()).await.map_err(|_unreached| Refusal::IssuerKeysUnread)?;
    TlsConnector::from(Arc::new(config)).connect(name, stream).await.map_err(|_unshaken| Refusal::IssuerKeysUnread)
}

/// The operating system's roots. A certificate of the file that is no root is passed, as an operating system's own file may hold one; a
/// file with none is refused.
fn roots() -> Result<RootCertStore, Refusal> {
    let mut certificates = Vec::new();
    for certificate in CertificateDer::pem_file_iter(ROOTS).map_err(|_no_file| Refusal::IssuerKeysUnread)? {
        certificates.push(certificate.map_err(|_unread| Refusal::IssuerKeysUnread)?);
    }
    let mut store = RootCertStore::empty();
    let (added, _passed) = store.add_parsable_certificates(certificates);
    if added == 0 { Err(Refusal::IssuerKeysUnread) } else { Ok(store) }
}
