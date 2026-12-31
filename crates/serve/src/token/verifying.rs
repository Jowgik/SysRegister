//! The check of an ID token under its issuer's keys.

use super::issuer_key::IssuerKey;
use super::named::named;
use super::signed_in::SignedIn;
use super::trusted::Trusted;
use contract::refusal::Refusal;

impl Trusted<'_> {
    /// The sign-in, when the token holds under `keys`, the issuer's key set, at `now` (the wall's time, in seconds since 1970) for the
    /// device's key `device`.
    ///
    /// # Errors
    /// `IssuerKeyUnknown`; `IssuerKeyWrongType`; `TokenSignatureFails`; `AudienceWrong`; `TokenExpired`; `TokenNotYetValid`;
    /// `TokenNonceWrong`; `TokenSubjectMissing`.
    pub fn verified(self, keys: &[IssuerKey], device: &[u8; 32], now: i64) -> Result<SignedIn, Refusal> {
        let token = self.token;
        let key = named(keys, token.kid.as_deref())?;
        token.holds_under(key)?;
        if !token.claims.aud.names(&self.issuer.audience) {
            return Err(Refusal::AudienceWrong);
        }
        if token.claims.exp <= now {
            return Err(Refusal::TokenExpired);
        }
        if let Some(nbf) = token.claims.nbf
            && nbf > now
        {
            return Err(Refusal::TokenNotYetValid);
        }
        token.asked_for(device)?;
        let subject = match token.claims.sub {
            Some(subject) if !subject.is_empty() => subject,
            Some(_empty) => return Err(Refusal::TokenSubjectMissing),
            None => return Err(Refusal::TokenSubjectMissing),
        };
        Ok(SignedIn { issuer: token.claims.iss, subject, device: *device, token: token.text, key: key.clone() })
    }
}
