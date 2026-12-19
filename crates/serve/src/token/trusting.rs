//! The finding of an ID token's issuer among a key's own.

use super::id_token::IdToken;
use super::token_key::TokenKey;
use super::trusted::Trusted;
use contract::refusal::Refusal;

impl TokenKey {
    /// The ID token with the issuer of this key that its `iss` names: read before the issuer's keys are, so the only address read for
    /// a sign-in is one the key holds.
    ///
    /// # Errors
    /// `IssuerNotTrusted` when no issuer of the key has the token's `iss`.
    pub fn trusted(&self, token: IdToken) -> Result<Trusted<'_>, Refusal> {
        for issuer in &self.issuers {
            if issuer.issuer == token.claims.iss {
                return Ok(Trusted { token, issuer });
            }
        }
        Err(Refusal::IssuerNotTrusted)
    }
}
