//! A JWK as an issuer answers it.

use serde::Deserialize;

/// A JWK's `kty` (RFC 7518 section 6.1): a type the check reads, or any other.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "String")]
pub enum KeyType {
    /// `RSA`.
    Rsa,
    /// `EC`.
    Ec,
    /// `OKP` (RFC 8037 section 2).
    Okp,
    /// A type no ID token is checked under.
    Unchecked,
}

impl From<String> for KeyType {
    fn from(text: String) -> Self {
        if text == "RSA" {
            Self::Rsa
        } else if text == "EC" {
            Self::Ec
        } else if text == "OKP" {
            Self::Okp
        } else {
            Self::Unchecked
        }
    }
}

/// A JWK's `crv`: a curve the check reads, or any other.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "String")]
pub enum Curve {
    /// `P-256`.
    P256,
    /// `Ed25519`.
    Ed25519,
    /// A curve no ID token is checked under.
    Unchecked,
}

impl From<String> for Curve {
    fn from(text: String) -> Self {
        if text == "P-256" {
            Self::P256
        } else if text == "Ed25519" {
            Self::Ed25519
        } else {
            Self::Unchecked
        }
    }
}

/// A JWK, as much of it as the check reads.
#[derive(Debug, Deserialize)]
pub struct Jwk {
    pub(super) kty: KeyType,
    pub(super) kid: Option<String>,
    pub(super) crv: Option<Curve>,
    pub(super) n: Option<String>,
    pub(super) e: Option<String>,
    pub(super) x: Option<String>,
    pub(super) y: Option<String>,
}
