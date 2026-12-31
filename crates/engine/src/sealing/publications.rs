//! What a wall has published of its two chains.

use crate::refusal::Refusal;
use base::id::Uuid;
use seal::head::HeadSource;
use seal::publish::Publication;
use seal::refusal_log::log_of;

/// What a wall has published: the last signed head of its blocks and the last of its log of refusal units, each compared with its own
/// chain alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Publications {
    /// The last signed head of the wall's blocks.
    pub(crate) blocks: Publication,
    /// The last signed head of the wall's log of refusal units.
    pub(crate) refusals: Publication,
}

impl Publications {
    /// The latest head of each chain of `wall` in `heads`, each checked against the sealer's key `key`.
    ///
    /// # Errors
    /// `PublishUnreachable` when `heads` cannot be reached; `HeadSignatureRefused` for a head `key` did not sign.
    pub(crate) async fn latest(heads: &(impl HeadSource + ?Sized), key: &ed25519_dalek::VerifyingKey, wall: Uuid) -> Result<Self, Refusal> {
        let blocks = heads.latest(wall).await?.publication(key)?;
        let refusals = heads.latest(log_of(wall)?).await?.publication(key)?;
        Ok(Self { blocks, refusals })
    }
}
