//! An ID token as read, not yet checked.

use super::algorithm::Algorithm;
use super::claims::Claims;

/// An ID token as read, not yet checked: its header's algorithm and key id, its claims, the bytes its signature signs and the
/// signature.
#[derive(Debug)]
pub struct IdToken {
    pub(super) text: String,
    pub(super) algorithm: Algorithm,
    pub(super) kid: Option<String>,
    pub(super) claims: Claims,
    pub(super) signed: Vec<u8>,
    pub(super) signature: Vec<u8>,
}

impl IdToken {
    /// The token's `iss`, as it names it, unchecked.
    #[must_use]
    pub fn issuer(&self) -> &str {
        &self.claims.iss
    }
}
