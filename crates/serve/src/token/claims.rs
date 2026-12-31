//! An ID token's claims.

use super::audience::Audience;
use serde::Deserialize;
use std::fmt;

/// An ID token's claims, as much of them as the check reads. The subject and the nonce are in no `Debug`.
#[derive(Deserialize)]
pub struct Claims {
    pub(super) iss: String,
    pub(super) sub: Option<String>,
    pub(super) aud: Audience,
    pub(super) exp: i64,
    pub(super) nbf: Option<i64>,
    pub(super) nonce: Option<String>,
}

impl fmt::Debug for Claims {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Claims").field("iss", &self.iss).field("aud", &self.aud).field("exp", &self.exp).field("nbf", &self.nbf).finish_non_exhaustive()
    }
}
