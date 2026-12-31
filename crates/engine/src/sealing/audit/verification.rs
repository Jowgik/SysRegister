//! The door to the whole verification of a wall.

use crate::refusal::Refusal;
use crate::sealing::Publications;
use crate::walls::Walls;
use crate::writer::Writer;
use seal::head::HeadSource;
use seal::publish::Publication;
use seal::verify::Report;

impl Walls {
    /// `verify` against the head the sealer signed last (design-gates.md gate 1: "the verifier checks against that head"): the
    /// latest head of the wall in `heads`, checked against the sealer's public key `key`, is what the wall is compared with, so
    /// a removed tail is named whatever rows remain, and the latest head of its log of refusal units is what the log is compared with. A
    /// head that is not the sealer's signature is refused, never read as no head.
    ///
    /// # Errors
    /// `HeadSignatureRefused` (through the seal's refusal) when the latest head is not signed by `key`; as `verify`.
    pub async fn verify_anchored(&self, by: &Writer, heads: &impl HeadSource, key: &ed25519_dalek::VerifyingKey) -> Result<Report<Refusal>, Refusal> {
        let published = Publications::latest(heads, key, by.wall()).await?;
        self.begin(by).await?.verify(&published).await
    }

    /// `verify` with the wall's log of refusal units compared with the latest head of it this engine's own head store holds, so units taken
    /// out of the log's end are named: what the front answers a check of the wall with.
    ///
    /// # Errors
    /// `PublishUnreachable` or `HeadSignatureRefused` (through the seal's refusal) for the log's head; as `verify`.
    pub async fn verify_logged(&self, by: &Writer, publication: &Publication) -> Result<Report<Refusal>, Refusal> {
        let latest = Publications::latest(self.anchor().heads(), self.anchor().key(), by.wall()).await?;
        self.begin(by).await?.verify(&Publications { blocks: publication.clone(), refusals: latest.refusals }).await
    }

    /// Verify the seal of the wall `by` serves: every block stored and every row of the wall, against what the wall has published. The report
    /// names each finding (a row changed, removed, added, refused or unverifiable, a block changed or removed, a gap in the
    /// numbers, a cut tail, a transaction not sealed) and says how many blocks and commits it checked, so a clean wall is a
    /// report with none. Nothing is
    /// published by the engine yet (design/rulings.md R9 is not built): the publication to compare is given by the caller.
    /// It is of the wall's blocks: the log of refusal units is held to its own chain and rows and to no signed head, which
    /// `verify_anchored` and `verify_logged` read.
    /// The rows are read statement by statement, so verify a wall while its writer is quiet.
    ///
    /// # Errors
    /// The database's refusal, the seal's refusal of a stored block, or the seal's refusal of the comparison.
    pub async fn verify(&self, by: &Writer, publication: &Publication) -> Result<Report<Refusal>, Refusal> {
        self.begin(by).await?.verify(&Publications { blocks: publication.clone(), refusals: Publication::Nothing }).await
    }
}
