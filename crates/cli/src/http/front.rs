//! The front at an address.

use crate::Failure;

/// The scheme an address is given with.
const SCHEME: &str = "http://";

/// The front at an address: its host and its port.
#[derive(Debug, Clone)]
pub struct Front {
    pub(super) host: String,
    pub(super) port: u16,
}

impl Front {
    /// The front at `url`, `http://host:port`.
    ///
    /// # Errors
    /// `Usage` for an address that is not `http://host:port`.
    pub fn at(url: &str) -> Result<Self, Failure> {
        let address = url.strip_prefix(SCHEME).ok_or(Failure::Usage)?.trim_end_matches('/');
        let (host, port) = address.rsplit_once(':').ok_or(Failure::Usage)?;
        if host.is_empty() || host.contains('/') {
            return Err(Failure::Usage);
        }
        Ok(Self { host: String::from(host), port: port.parse::<u16>().map_err(|_not_a_port| Failure::Usage)? })
    }
}
