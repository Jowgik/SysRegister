//! Makes the proof of a version's leaf.

use super::table::Read;
use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Writer;
use seal::leaves::Leaves;
use seal::refusal::Refusal as SealRefusal;
use seal::tree::{Proof, Tree};
use store::record::state::VersionColumn;
use store::stored::Cell;

impl Walls {
    /// The proof of `version`'s leaf among the leaves its transaction's commit wrote in the unit versions table: every version that
    /// transaction made, in the one order a commit seals them in (`VersionRow::in_sealed_order`).
    ///
    /// # Errors
    /// The seal's `ProofIndexOutOfRange` when the transaction's versions do not hold `version`, and its refusals of the leaves and the
    /// tree; the database's refusal and the refusal of a row whose tag fails.
    pub(super) async fn proof_of(&self, by: &Writer, version: &record::state::VersionRow<base::mark::Read>) -> Result<Proof, Refusal> {
        let mut written: Vec<record::state::VersionRow<base::mark::Read>> =
            self.select(by, &Read::<record::state::VersionRow<base::mark::Read>>::of()?.equals(VersionColumn::Tx, Cell::Id(version.tx()))).await?;
        record::state::VersionRow::in_sealed_order(&mut written);
        let index = record::state::VersionRow::sealed_index(&written, version.unit(), version.version()).ok_or(SealRefusal::ProofIndexOutOfRange)?;
        let leaves = Leaves::parse(written.iter().map(record::state::VersionRow::leaf).collect())?;
        Ok(Tree::build(&leaves)?.proof(index)?)
    }
}
