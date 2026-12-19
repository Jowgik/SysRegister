//! A JWS header.

use serde::Deserialize;

/// A JWS header, as much of it as the check reads.
#[derive(Debug, Deserialize)]
pub struct Header {
    pub(super) alg: String,
    pub(super) kid: Option<String>,
}
