//! An ID token as read, not yet checked.

use super::algorithm::Algorithm;
use super::claims::Claims;
use std::fmt;
use zeroize::Zeroizing;

/// An ID token as read, not yet checked: its header's algorithm and key id, its claims, the bytes its signature signs and the
/// signature. Its text, those bytes and the signature are in no `Debug`, and its text is wiped when it is dropped.
pub struct IdToken {
    pub(super) text: Zeroizing<String>,
    pub(super) algorithm: Algorithm,
    pub(super) kid: Option<String>,
    pub(super) claims: Claims,
    pub(super) signed: Vec<u8>,
    pub(super) signature: Vec<u8>,
}

impl fmt::Debug for IdToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("IdToken").field("algorithm", &self.algorithm).field("kid", &self.kid).field("claims", &self.claims).finish_non_exhaustive()
    }
}

impl IdToken {
    /// The token's `iss`, as it names it, unchecked.
    #[must_use]
    pub fn issuer(&self) -> &str {
        &self.claims.iss
    }
}
