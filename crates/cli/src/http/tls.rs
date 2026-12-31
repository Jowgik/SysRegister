//! Speaks TLS to a server: rustls with graviola as its provider, as the front and the host program do, the server's certificate held to
//! the operating system's own roots and the host's name.

use crate::http::unanswered::Broken;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use std::net::TcpStream;
use std::sync::Arc;

/// The operating system's roots: its certificate store on macOS and Windows, its certificate file on Linux, each read by its own rule
/// (`rustls-native-certs`). A certificate that is no root, or one that was not read, is passed; a store that gave none is refused.
fn roots() -> Result<RootCertStore, Broken> {
    let found = rustls_native_certs::load_native_certs();
    let mut store = RootCertStore::empty();
    let (added, _passed) = store.add_parsable_certificates(found.certs);
    if added == 0 { Err(Broken::NoRoots) } else { Ok(store) }
}

/// `stream` under TLS to `host`. The handshake is made by the first write, whose failure names a certificate that does not hold.
pub(super) fn secured(host: &str, stream: TcpStream) -> Result<StreamOwned<ClientConnection, TcpStream>, Broken> {
    let config = ClientConfig::builder_with_provider(Arc::new(rustls_graviola::default_provider()))
        .with_safe_default_protocol_versions()
        .map_err(Broken::Unmade)?
        .with_root_certificates(roots()?)
        .with_no_client_auth();
    let name = ServerName::try_from(String::from(host)).map_err(|_unnamed| Broken::Unnamed)?;
    let connection = ClientConnection::new(Arc::new(config), name).map_err(Broken::Unmade)?;
    Ok(StreamOwned::new(connection, stream))
}
