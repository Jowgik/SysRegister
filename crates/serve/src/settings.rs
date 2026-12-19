//! The settings a front is started with.

use std::path::PathBuf;

/// The front's settings: where it listens and the two databases (ADR 0005 section 3).
#[derive(Debug, Clone)]
pub struct Settings {
    /// The address it listens on.
    pub(crate) address: String,
    /// The sandbox walls' database.
    pub(crate) sandbox: String,
    /// The live and platform walls' database.
    pub(crate) live: String,
    /// The portal's public key on the platform wall, base64 of its 32 bytes.
    pub(crate) portal: String,
    /// The wall keys' database: the engine's production key service (`engine::keys::KeyStore`, ADR 0005, Asked 2).
    pub(crate) keys: String,
    /// The product's database cap in bytes, when a free product's front is started with one (`SREG_DATABASE_LIMIT`); a paid
    /// product's front is started without it.
    pub(crate) limit: Option<u64>,
    /// The product's folder (`SREG_PRODUCT_DIR`), holding the service files and the usage ledger; absent, the ops routes and
    /// usage counters refuse or count nothing, never falling back to a temporary or in-memory store.
    pub(crate) product_dir: Option<PathBuf>,
}

impl Settings {
    /// Settings given directly, for a caller that starts a front without the environment: a test's in-process
    /// server, which reads its databases and portal key from its own harness.
    #[must_use]
    pub fn new(address: String, sandbox: String, live: String, portal: String, keys: String) -> Self {
        Self { address, sandbox, live, portal, keys, limit: None, product_dir: None }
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
