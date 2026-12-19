//! An issuer's public key.

/// An issuer's public key, as its key set holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Public {
    /// An RSA key: its PKCS#1 `RSAPublicKey` DER.
    Rsa(Vec<u8>),
    /// A P-256 key: its uncompressed point.
    P256(Vec<u8>),
    /// An Ed25519 key.
    Ed25519([u8; 32]),
    /// A key of a type or curve no ID token of the token key is checked under.
    Other,
}
