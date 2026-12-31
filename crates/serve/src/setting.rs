//! A setting's one name in the front's environment.

/// A setting the front reads from its environment, each by its one name, which is what `Debug` shows: the message of a stop names
/// what to set.
#[derive(Clone, PartialEq, Eq)]
pub enum Setting {
    /// `SREG_FRONT_ADDRESS`.
    Address,
    /// `SREG_SANDBOX_URL`.
    Sandbox,
    /// `SREG_LIVE_URL`.
    Live,
    /// `SREG_PORTAL_KEY`.
    Portal,
    /// `SREG_KEYS_URL`.
    Keys,
    /// `SREG_DATABASE_LIMIT`, a free product's database cap in bytes: absent, no cap. The product's host writes it from the terms of the
    /// product's plan (`control::plan::Terms`, `database_hard_limit_bytes`); it is no operator's setting and no template names it.
    Limit,
    /// `SREG_PRODUCT_DIR`, the product's folder, holding the service files and the usage ledger: absent, the ops routes refuse
    /// and no usage counter is appended.
    ProductDir,
    /// `SREG_LIVE_POOL`, the connections the front opens to the product's live database, written by its host from its server size.
    LivePool,
    /// `SREG_SANDBOX_REQUESTS_A_SECOND`, the requests a second a key of a sandbox wall may make: absent, no limit
    /// (`RequestLimit::Unlimited`).
    SandboxRequests,
    /// `SREG_LIVE_REQUESTS_A_SECOND`, the requests a second a key of a live wall may make: absent, no limit.
    LiveRequests,
}

impl Setting {
    /// The variable's name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Address => "SREG_FRONT_ADDRESS",
            Self::Sandbox => "SREG_SANDBOX_URL",
            Self::Live => "SREG_LIVE_URL",
            Self::Portal => "SREG_PORTAL_KEY",
            Self::Keys => "SREG_KEYS_URL",
            Self::Limit => "SREG_DATABASE_LIMIT",
            Self::ProductDir => "SREG_PRODUCT_DIR",
            Self::LivePool => "SREG_LIVE_POOL",
            Self::SandboxRequests => "SREG_SANDBOX_REQUESTS_A_SECOND",
            Self::LiveRequests => "SREG_LIVE_REQUESTS_A_SECOND",
        }
    }
}

impl std::fmt::Debug for Setting {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}
