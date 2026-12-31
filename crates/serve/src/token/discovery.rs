//! An issuer's discovery document.

use serde::Deserialize;

/// As much of an `OpenID` Connect discovery document as the read of an issuer's keys needs (`OpenID` Connect Discovery 1.0, section 3).
#[derive(Debug, Deserialize)]
pub struct Discovery {
    pub(super) issuer: String,
    pub(super) jwks_uri: String,
}
