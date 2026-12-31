//! The algorithm an ID token is signed by.

use contract::refusal::Refusal;
use serde::Deserialize;
use serde::de::value::{Error, StringDeserializer};

/// The algorithm an ID token is signed by: the asymmetric ones alone. `none` and the HMAC algorithms are refused when the token is read.
#[derive(Debug, Clone,PartialEq, Eq, Deserialize)]
pub enum Algorithm {
    /// RSASSA-PKCS1-v1_5 with SHA-256.
    #[serde(rename = "RS256")]
    Rs256,
    /// ECDSA on P-256 with SHA-256.
    #[serde(rename = "ES256")]
    Es256,
    /// Ed25519.
    #[serde(rename = "EdDSA")]
    EdDsa,
}

impl Algorithm {
    /// The algorithm a JWS header's `alg` names, read by the enum's own names: any other is no algorithm of this type.
    ///
    /// # Errors
    /// `TokenAlgorithmRefused` for any other.
    pub(super) fn of(alg: String) -> Result<Self, Refusal> {
        Self::deserialize(StringDeserializer::<Error>::new(alg)).map_err(|_not_taken| Refusal::TokenAlgorithmRefused)
    }
}
