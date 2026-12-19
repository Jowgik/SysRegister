//! The writer's tip taken from the wall's stored chain.

use super::blocks::Blocks;
use crate::refusal::Refusal;
use crate::store::Work;
use seal::head::HeadSource;
use seal::tip::Tip;
use seal::verify::Verdict;

/// The seal inside a wall's database transaction.
impl Work {
    /// The wall's chain as the writer resumes it: the tip after the last block of a chain the seal found intact against the
    /// latest head the sealer signed (design.md E5, section 11: "Tag or head mismatch: Wall stops writes"), or the tip of a
    /// wall with none. The head is read from `heads` and checked against `key` before the blocks are read: a head that is not
    /// the sealer's signature is refused, never read as no head, and a chain that does not match the head (a changed block, a
    /// cut tail, a store rolled back) is not resumed.
    ///
    /// # Errors
    /// `PublishUnreachable` when `heads` cannot be reached, `HeadSignatureRefused` when its latest head is not signed by `key`,
    /// the database's refusal, the seal's refusal of a stored block, or `ChainNotIntact` when the blocks do not hold together
    /// or do not match the head.
    pub(crate) async fn resume(&mut self, heads: &(impl HeadSource + ?Sized), key: &ed25519_dalek::VerifyingKey) -> Result<Tip, Refusal> {
        let publication = heads.latest(self.wall()).await?.publication(key)?;
        let blocks = Blocks::read(self).await?;
        match blocks.chain.intact(&publication)? {
            Verdict::Intact(intact) => Ok(Tip::after(&intact)),
            Verdict::Tampered(report) => Err(Refusal::ChainNotIntact(Box::new(report))),
        }
    }
}
