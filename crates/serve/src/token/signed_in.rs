//! An app user's sign-in that held.

use super::issuer_key::IssuerKey;

/// An app user's sign-in that held: who the issuer says the user is, the device's key, and the ID token with the issuer's key it held
/// under. Made by `Trusted::verified` alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedIn {
    pub(super) issuer: String,
    pub(super) subject: String,
    pub(super) device: [u8; 32],
    pub(super) token: String,
    pub(super) key: IssuerKey,
}

impl SignedIn {
    /// The issuer's `iss`.
    #[must_use]
    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// The user's subject at the issuer, `sub`: with the issuer, the user's one identity.
    #[must_use]
    pub fn subject(&self) -> &str {
        &self.subject
    }

    /// The device's public key, which the user's acts are signed by.
    #[must_use]
    pub const fn device(&self) -> &[u8; 32] {
        &self.device
    }

    /// The ID token, as the issuer gave it.
    #[must_use]
    pub fn token(&self) -> &str {
        &self.token
    }

    /// The issuer's key the token held under.
    #[must_use]
    pub const fn key(&self) -> &IssuerKey {
        &self.key
    }
}
