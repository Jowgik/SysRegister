//! The door to the whole verification of a wall.

use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Writer;
use seal::head::HeadSource;
use seal::publish::Publication;
use seal::verify::Report;

impl Walls {
    /// `verify` against the head the sealer signed last (design-gates.md gate 1: "the verifier checks against that head"): the
    /// latest head of the wall in `heads`, checked against the sealer's public key `key`, is what the wall is compared with, so
    /// a removed tail is named whatever rows remain. A head that is not the sealer's signature is refused, never read as no head.
    ///
    /// # Errors
    /// `HeadSignatureRefused` (through the seal's refusal) when the latest head is not signed by `key`; as `verify`.
    pub async fn verify_anchored(&self, by: &Writer, heads: &impl HeadSource, key: &ed25519_dalek::VerifyingKey) -> Result<Report<Refusal>, Refusal> {
        let publication = heads.latest(by.wall()).await?.publication(key)?;
        self.verify(by, &publication).await
    }

    /// Verify the seal of the wall `by` serves: every block stored and every row of the wall, against what the wall has published. The report
    /// names each finding (a row changed, removed, added, refused or unverifiable, a block changed or removed, a gap in the
    /// numbers, a cut tail, a transaction not sealed) and says how many blocks and commits it checked, so a clean wall is a
    /// report with none. Nothing is
    /// published by the engine yet (design/rulings.md R9 is not built): the publication to compare is given by the caller.
    /// The rows are read statement by statement, so verify a wall while its writer is quiet.
    ///
    /// # Errors
    /// The database's refusal, the seal's refusal of a stored block, or the seal's refusal of the comparison.
    pub async fn verify(&self, by: &Writer, publication: &Publication) -> Result<Report<Refusal>, Refusal> {
        self.begin(by).await?.verify(publication).await
    }
}
