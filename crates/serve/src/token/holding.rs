//! The two checks of an ID token that need no time: its signature under one key, and its nonce for one device.

use super::algorithm::Algorithm;
use super::der;
use super::id_token::IdToken;
use super::issuer_key::IssuerKey;
use super::nonce::nonce_of;
use super::public::Public;
use contract::refusal::Refusal;

impl IdToken {
    /// The token's signature held under `key`: the one check of it, for a sign-in and for the replay of one.
    ///
    /// # Errors
    /// `IssuerKeyWrongType`; `TokenSignatureFails`; `TokenAlgorithmRefused` when the provider holds no verifier.
    pub(super) fn holds_under(&self, key: &IssuerKey) -> Result<(), Refusal> {
        let (public, signature) = match (&self.algorithm, &key.public) {
            (Algorithm::Rs256, Public::Rsa(der)) => (der.clone(), self.signature.clone()),
            (Algorithm::Es256, Public::P256(point)) => (point.clone(), der::ecdsa_signature(&self.signature)?),
            (Algorithm::EdDsa, Public::Ed25519(public)) => (public.to_vec(), self.signature.clone()),
            (Algorithm::Rs256 | Algorithm::Es256 | Algorithm::EdDsa, Public::Rsa(_) | Public::P256(_) | Public::Ed25519(_) | Public::Other) => {
                return Err(Refusal::IssuerKeyWrongType);
            }
        };
        self.algorithm.verifier()?.verify_signature(&public, &self.signed, &signature).map_err(|_fails| Refusal::TokenSignatureFails)
    }

    /// The token held to the device key `device` it was asked for, by its nonce.
    ///
    /// # Errors
    /// `TokenNonceWrong`.
    pub(super) fn asked_for(&self, device: &[u8; 32]) -> Result<(), Refusal> {
        if self.claims.nonce.as_deref() == Some(nonce_of(device).as_str()) { Ok(()) } else { Err(Refusal::TokenNonceWrong) }
    }
}
