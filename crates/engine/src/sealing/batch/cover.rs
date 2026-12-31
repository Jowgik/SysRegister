//! The leaves of one table's rows a commit reaches.

use crate::refusal::Refusal;
use crate::sealing::Reach;
use crate::sealing::covered::Covered;
use crate::sheet::Sheet;
use base::refusal::Refusal as UnitRefusal;
use store::stored::Cover;

impl Sheet {
    /// The leaves of the rows of `S` the commit reaches, as they were made when the rows were put, in ascending order: the rows of a
    /// commit are a set, so no order of the store matters.
    ///
    /// # Errors
    /// `StatementMismatch` for a row type the writer makes no leaf of.
    pub(super) fn cover<S: Covered + 'static>(&self, reach: &Reach) -> Result<Vec<[u8; 32]>, Refusal> {
        match S::REACH.cover() {
            Cover::Leaf => {}
            Cover::Nothing => return Err(UnitRefusal::StatementMismatch.into()),
        }
        let mut leaves = Vec::new();
        let table = S::sealed();
        for key in reach.keys(&S::REACHED) {
            leaves.extend_from_slice(self.leaves(table.clone(), key)?);
        }
        leaves.sort_unstable();
        Ok(leaves)
    }
}
