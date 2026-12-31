//! Is an app user's sign-in, read.

use base::id::Uuid;
use zeroize::Zeroizing;

/// A sign-in, parsed: the token key's publishable id, the ID token as text, in no `Debug` and wiped when it is dropped, and the device's
/// public key.
#[derive(Clone)]
pub struct SignIn {
    pub(super) publishable: Uuid,
    pub(super) token: Zeroizing<String>,
    pub(super) public: [u8; 32],
}

impl std::fmt::Debug for SignIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignIn").field("publishable", &self.publishable).field("token", &"redacted").field("public", &self.public).finish()
    }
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

#[cfg(test)]
#[path = "../../tests/doors/id_token.rs"]
mod doors;
