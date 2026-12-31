//! Where a wall's two chains end, for the writer that goes on from them.

use crate::refusal::Refusal;
use crate::store::Work;
use seal::head::HeadSource;
use seal::tip::Tip;

/// Where a wall's two chains end: its blocks, one for each commit, and the log of the units its refused moves name
/// (`crate::refusal_units`). The writer holds both together, so a batch dropped or put back moves neither alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tips {
    /// The tip of the wall's blocks.
    pub(crate) blocks: Tip,
    /// The tip of the wall's log of refusal units.
    pub(crate) refusals: Tip,
}

impl Work {
    /// Both tips of this transaction's wall, each resumed against the latest head the sealer signed of its chain.
    ///
    /// # Errors
    /// As `resume` and `resume_refusals`.
    pub(crate) async fn resume_both(&mut self, heads: &(impl HeadSource + ?Sized), key: &ed25519_dalek::VerifyingKey) -> Result<Tips, Refusal> {
        Ok(Tips { blocks: self.resume(heads, key).await?, refusals: self.resume_refusals(heads, key).await? })
    }
}
