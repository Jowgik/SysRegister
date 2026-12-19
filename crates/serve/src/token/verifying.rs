//! The check of an ID token under its issuer's keys.

use super::algorithm::Algorithm;
use super::der;
use super::issuer_key::IssuerKey;
use super::named::named;
use super::nonce::nonce_of;
use super::public::Public;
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
        let (public, signature) = match (token.algorithm, &key.public) {
            (Algorithm::Rs256, Public::Rsa(der)) => (der.clone(), token.signature.clone()),
            (Algorithm::Es256, Public::P256(point)) => (point.clone(), der::ecdsa_signature(&token.signature)?),
            (Algorithm::EdDsa, Public::Ed25519(public)) => (public.to_vec(), token.signature.clone()),
            (Algorithm::Rs256 | Algorithm::Es256 | Algorithm::EdDsa, Public::Rsa(_) | Public::P256(_) | Public::Ed25519(_) | Public::Other) => {
                return Err(Refusal::IssuerKeyWrongType);
            }
        };
        token.algorithm.verifier()?.verify_signature(&public, &token.signed, &signature).map_err(|_fails| Refusal::TokenSignatureFails)?;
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
        if token.claims.nonce.as_deref() != Some(nonce_of(device).as_str()) {
            return Err(Refusal::TokenNonceWrong);
        }
        let subject = match token.claims.sub {
            Some(subject) if !subject.is_empty() => subject,
            Some(_empty) => return Err(Refusal::TokenSubjectMissing),
            None => return Err(Refusal::TokenSubjectMissing),
        };
        Ok(SignedIn { issuer: token.claims.iss, subject, device: *device, token: token.text, key: key.clone() })
    }
}
