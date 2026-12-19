//! A JWK as an issuer answers it.

use serde::Deserialize;

/// A JWK, as much of it as the check reads.
#[derive(Debug, Deserialize)]
pub struct Jwk {
    pub(super) kty: String,
    pub(super) kid: Option<String>,
    pub(super) crv: Option<String>,
    pub(super) n: Option<String>,
    pub(super) e: Option<String>,
    pub(super) x: Option<String>,
    pub(super) y: Option<String>,
}
