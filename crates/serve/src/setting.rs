//! A setting's one name in the front's environment.

/// A setting the front reads from its environment, each by its one name.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// `SREG_DATABASE_LIMIT`, a free product's database cap in bytes: absent, no cap.
    Limit,
    /// `SREG_PRODUCT_DIR`, the product's folder, holding the service files and the usage ledger: absent, the ops routes refuse
    /// and no usage counter is appended.
    ProductDir,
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
        }
    }
}
