//! One key of an issuer's key set.

use super::public::Public;

/// One key of an issuer's key set: its id, when it names one, and its public key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssuerKey {
    pub(super) kid: Option<String>,
    pub(super) public: Public,
}

impl IssuerKey {
    /// The key's id.
    #[must_use]
    pub fn kid(&self) -> Option<&str> {
        self.kid.as_deref()
    }

    /// The public key.
    #[must_use]
    pub const fn public(&self) -> &Public {
        &self.public
    }
}
