//! What a head store holds for a wall.

use super::signed::SignedHead;
use crate::publish::Publication;
use crate::refusal::Refusal;
use ed25519_dalek::VerifyingKey;

/// What a head store holds for a wall: no signed head yet, or the one asked for, the latest (`HeadSource::latest`) or the one at a
/// number (`HeadSource::at`). "No head" is a case, never an absent value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Anchored {
    /// The store holds no head of the wall, or none at the number asked.
    Nothing,
    /// The signed head asked for: the one with the highest number for `latest`, the one at the number for `at`.
    Latest(SignedHead),
}

impl Anchored {
    /// The publication the verifier compares a chain with: nothing, or the latest head once its signature is checked.
    ///
    /// # Errors
    /// `HeadSignatureRefused` when the latest head is not signed by the sealer's key.
    pub fn publication(&self, key: &VerifyingKey) -> Result<Publication, Refusal> {
        match self {
            Self::Nothing => Ok(Publication::Nothing),
            Self::Latest(head) => head.published(key).map(Publication::Latest),
        }
    }
}
