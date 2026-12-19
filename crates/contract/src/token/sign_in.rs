//! Is an app user's sign-in, read.

use base::id::Uuid;

/// A sign-in, parsed: the token key's publishable id, the ID token as text and the device's public key.
#[derive(Debug, Clone)]
pub struct SignIn {
    pub(super) publishable: Uuid,
    pub(super) token: String,
    pub(super) public: [u8; 32],
}

impl SignIn {
    /// The token key's publishable id.
    #[must_use]
    pub const fn publishable(&self) -> Uuid {
        self.publishable
    }

    /// The ID token, as the issuer gave it.
    #[must_use]
    pub fn token(&self) -> &str {
        &self.token
    }

    /// The device's public key.
    #[must_use]
    pub const fn public(&self) -> &[u8; 32] {
        &self.public
    }
}
