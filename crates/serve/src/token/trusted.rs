//! An ID token of a trusted issuer.

use super::id_token::IdToken;
use super::issuer::Issuer;

/// An ID token whose `iss` is an issuer the token key trusts, with that issuer.
#[derive(Debug)]
pub struct Trusted<'a> {
    pub(super) token: IdToken,
    pub(super) issuer: &'a Issuer,
}

impl Trusted<'_> {
    /// The issuer, whose discovery document names the key set to check the token under.
    #[must_use]
    pub const fn issuer(&self) -> &Issuer {
        self.issuer
    }
}
