//! Which certificates the store trusts.

use super::unconfigured::Unconfigured;
use aws_smithy_http_client::tls::TrustStore;

/// Which certificates the store trusts for a server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trust {
    /// The operating system's root certificates.
    NativeRoots,
    /// Only the certificates of this PEM file's bytes, no other root.
    Pem(Vec<u8>),
}

impl Trust {
    /// The PEM file `HEAD_STORE_CA_FILE` names when it is set, the operating system's roots when it is not.
    ///
    /// # Errors
    /// `CaFileUnreadable` when the variable is set and its file cannot be read.
    pub fn from_env() -> Result<Self, Unconfigured> {
        match std::env::var_os("HEAD_STORE_CA_FILE") {
            Some(path) => Ok(Self::Pem(std::fs::read(path).map_err(|_unreadable| Unconfigured::CaFileUnreadable)?)),
            None => Ok(Self::NativeRoots),
        }
    }

    pub(super) fn store(&self) -> TrustStore {
        match self {
            Self::NativeRoots => TrustStore::empty().with_native_roots(true),
            Self::Pem(pem) => TrustStore::empty().with_pem_certificate(pem.clone()),
        }
    }
}
