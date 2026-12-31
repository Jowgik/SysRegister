//! An issuer's public key.

use serde::{Deserialize, Serialize};

/// An issuer's public key, as its key set holds it. Each name of its written form is what the platform wall keeps (`KeptKey`) and is never
/// changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Public {
    /// An RSA key: its PKCS#1 `RSAPublicKey` DER.
    #[serde(rename = "rsa")]
    Rsa(Vec<u8>),
    /// A P-256 key: its uncompressed point.
    #[serde(rename = "p256")]
    P256(Vec<u8>),
    /// An Ed25519 key.
    #[serde(rename = "ed25519")]
    Ed25519([u8; 32]),
    /// A key of a type or curve no ID token of the token key is checked under.
    #[serde(rename = "other")]
    Other,
}
