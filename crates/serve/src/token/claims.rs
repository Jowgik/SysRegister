//! An ID token's claims.

use super::audience::Audience;
use serde::Deserialize;

/// An ID token's claims, as much of them as the check reads.
#[derive(Debug, Deserialize)]
pub struct Claims {
    pub(super) iss: String,
    pub(super) sub: Option<String>,
    pub(super) aud: Audience,
    pub(super) exp: i64,
    pub(super) nbf: Option<i64>,
    pub(super) nonce: Option<String>,
}
