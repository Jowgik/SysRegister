//! The settings a front is started with.

use crate::request_limit::{RequestLimit, RequestLimits};
use std::path::PathBuf;
use zeroize::Zeroizing;

/// The front's settings: where it listens and the two databases (ADR 0005 section 3).
#[derive(Clone)]
pub struct Settings {
    /// The address it listens on.
    pub(crate) address: String,
    /// The sandbox walls' database. Its URL holds a password, so it is in no `Debug` and is wiped when it is dropped, as `live`'s and
    /// `keys`' are.
    pub(crate) sandbox: Zeroizing<String>,
    /// The live and platform walls' database.
    pub(crate) live: Zeroizing<String>,
    /// The portal's public key on the platform wall, base64 of its 32 bytes.
    pub(crate) portal: String,
    /// The wall keys' database: the engine's production key service (`engine::keys::KeyStore`, ADR 0005, Asked 2).
    pub(crate) keys: Zeroizing<String>,
    /// The product's database cap in bytes, when a free product's front is started with one (`SREG_DATABASE_LIMIT`); a paid
    /// product's front is started without it.
    pub(crate) limit: Option<u64>,
    /// The product's folder (`SREG_PRODUCT_DIR`), holding the service files and the usage ledger; absent, the ops routes and
    /// usage counters refuse or count nothing, never falling back to a temporary or in-memory store.
    pub(crate) product_dir: Option<PathBuf>,
    /// The connections the front opens to the live database (`SREG_LIVE_POOL`), given by its host from the server's size.
    pub(crate) live_pool: u32,
    /// The requests a second a key of each environment may make (`SREG_SANDBOX_REQUESTS_A_SECOND`, `SREG_LIVE_REQUESTS_A_SECOND`).
    pub(crate) requests: RequestLimits,
}

impl std::fmt::Debug for Settings {
    /// The three databases' URLs, each of which holds a password, are left out.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Settings")
            .field("address", &self.address)
            .field("portal", &self.portal)
            .field("limit", &self.limit)
            .field("product_dir", &self.product_dir)
            .field("live_pool", &self.live_pool)
            .field("requests", &self.requests)
            .finish_non_exhaustive()
    }
}

impl Settings {
    /// Settings given directly, for a caller that starts a front without the environment: a test's in-process
    /// server, which reads its databases and portal key from its own harness. They state no limit of requests a second
    /// (`with_requests` states one).
    #[must_use]
    pub fn new(address: String, sandbox: String, live: String, portal: String, keys: String) -> Self {
        let requests = RequestLimits::new(RequestLimit::Unlimited, RequestLimit::Unlimited);
        Self { address, sandbox: Zeroizing::new(sandbox), live: Zeroizing::new(live), portal, keys: Zeroizing::new(keys), limit: None, product_dir: None, live_pool: crate::start::FRONT_LIVE_POOL, requests }
    }

    /// The same settings, with `requests` the requests a second a key of each environment may make.
    #[must_use]
    pub fn with_requests(self, requests: RequestLimits) -> Self {
        Self { requests, ..self }
    }

    /// Whether a product's database is at or over its cap, with the cap set: `admit`'s one input.
    #[must_use]
    pub const fn limit(&self) -> Option<u64> {
        self.limit
    }

    /// The address it listens on.
    #[must_use]
    pub fn address(&self) -> &str {
        &self.address
    }
}
