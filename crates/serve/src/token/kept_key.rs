//! An issuer's public key as the platform wall keeps it, and the check of a kept ID token under it.

use super::id_token::IdToken;
use super::issuer_key::IssuerKey;
use super::signed_in::SignedIn;
use contract::refusal::Refusal;
use serde::{Deserialize, Serialize};

/// An issuer's public key as the platform wall keeps it: the issuer and its key, whole. It is no personal data. It is made from a sign-in
/// that held, or read back from the bytes the wall keeps, and by nothing else.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptKey {
    issuer: String,
    key: IssuerKey,
}

impl KeptKey {
    /// The key the sign-in `signed` held under.
    pub(crate) fn of(signed: &SignedIn) -> Self {
        Self { issuer: String::from(signed.issuer()), key: signed.key().clone() }
    }

    /// The key the platform wall's bytes hold.
    ///
    /// # Errors
    /// `IssuerKeysUnread` for bytes that hold no key.
    pub(crate) fn read(bytes: &[u8]) -> Result<Self, Refusal> {
        serde_json::from_slice(bytes).map_err(|_not_a_key| Refusal::IssuerKeysUnread)
    }

    /// The bytes the platform wall keeps, as `read` reads them back.
    ///
    /// # Errors
    /// `IssuerKeysUnread` when they cannot be written.
    pub(crate) fn written(&self) -> Result<Vec<u8>, Refusal> {
        serde_json::to_vec(self).map_err(|_unwritten| Refusal::IssuerKeysUnread)
    }

    /// The issuer, as its ID tokens name it.
    pub(crate) fn issuer(&self) -> &str {
        &self.issuer
    }

    /// The issuer's key.
    pub(crate) const fn key(&self) -> &IssuerKey {
        &self.key
    }

    /// The kept ID token `token` of this key's issuer checked again under the key: its signature holds and it was asked for the device key
    /// `device`. Its times are not read: they were held to the time of the sign-in, and a kept token outlives them.
    ///
    /// # Errors
    /// The refusals of `IdToken::holds_under` and `IdToken::asked_for`.
    pub(crate) fn rechecks(&self, token: &IdToken, device: &[u8; 32]) -> Result<(), Refusal> {
        token.holds_under(&self.key)?;
        token.asked_for(device)
    }
}
