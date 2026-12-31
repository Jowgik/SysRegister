//! One key of an issuer's key set.

use super::public::Public;
use serde::{Deserialize, Serialize};

/// One key of an issuer's key set: its id, when it names one, and its public key. Its written form is what the platform wall keeps of it
/// (`KeptKey`), so a field is added and never renamed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
