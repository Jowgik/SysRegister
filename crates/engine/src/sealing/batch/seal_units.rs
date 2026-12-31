//! Sealing the units a refusal names into the next block of the wall's log of them.

use crate::refusal::Refusal;
use crate::refusal_units::{RefusalSealRow, log::LOGGED};
use crate::sealing::{Commit, Sealed};
use crate::sheet::Sheet;
use seal::leaves::Listed;
use seal::tip::Tip;
use seal::written::Written;
use store::stored::Sink;

impl Sheet {
    /// Seal the units `commit` names after `tip`, the tip of the wall's log, under `wall_root`, and stage the row in this sheet, so it is
    /// committed with the refusal and with nothing else. The tip after it is returned; a commit that names no unit leaves the log as it is.
    ///
    /// # Errors
    /// The seal's refusal of the block, or the statement of its row.
    pub(crate) fn seal_units(&mut self, tip: &Tip, commit: &Commit, wall_root: [u8; 32]) -> Result<Tip, Refusal> {
        match (&commit.sealed, &commit.units) {
            (Sealed::Act(transaction), Listed::Leaves(leaves)) => {
                let (block, next) = tip.seal(&Written::of(LOGGED, leaves.clone()), wall_root)?;
                self.put(&RefusalSealRow::of(self.wall(), *transaction, &block)?)?;
                Ok(next)
            }
            (Sealed::Act(_), Listed::Empty) | (Sealed::Repeat(_), Listed::Empty | Listed::Leaves(_)) => Ok(tip.clone()),
        }
    }
}
