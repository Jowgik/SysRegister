//! An app user's sign-in that held.

use super::issuer_key::IssuerKey;
use std::fmt;
use zeroize::Zeroizing;

/// An app user's sign-in that held: who the issuer says the user is, the device's key, and the ID token with the issuer's key it held
/// under. Made by `Trusted::verified` alone. The token and the subject are in no `Debug`, and the token is wiped when it is dropped.
#[derive(Clone, PartialEq, Eq)]
pub struct SignedIn {
    pub(super) issuer: String,
    pub(super) subject: String,
    pub(super) device: [u8; 32],
    pub(super) token: Zeroizing<String>,
    pub(super) key: IssuerKey,
}

impl fmt::Debug for SignedIn {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("SignedIn").field("issuer", &self.issuer).field("device", &self.device).field("key", &self.key).finish_non_exhaustive()
    }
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
