//! Sealing a commit into the next block of its sheet.

use crate::refusal::Refusal;
use crate::sealing::{BlockRow, Commit, Hangs, Sealed};
use crate::sheet::Sheet;
// The row types `each_covered!` names, as the seal's list of them does.
use crate::declaration::fact::{FactDeclarationRow, FactEndRow};
use crate::declaration::measure::{MeasureEndRow, MeasureRow};
use crate::recorded::row::CommandRow;
use base::mark::Read;
use record::start::Start;
use seal::tip::Tip;
use store::stored::Sink;
use trigger::key::{KeyEndRow, KeyRow};

/// The seal inside a batch's sheet.
impl Sheet {
    /// Seal `commit` after `tip`, under `wall_root`, the wall's root after the batch the commit is in (design.md 4.6, section 6
    /// step 9, section 8), and stage the block's row in this sheet, so the block is committed with the batch and with
    /// nothing else. The tip after the block is returned, and is the writer's to keep only once the sheet is sent.
    ///
    /// # Errors
    /// The seal's refusal of the block, or the statement of its row.
    pub(crate) fn seal(&mut self, tip: &Tip, commit: &Commit, wall_root: [u8; 32]) -> Result<Tip, Refusal> {
        let mut written = commit.written.clone();
        match commit.sealed {
            Sealed::Act(transaction) => {
                let reach = self.reach_of(transaction)?;
                macro_rules! cover_into {
                    ($row:ty) => {
                        written = written.listed(<$row as Hangs>::sealed(), self.cover::<$row>(&reach)?)?;
                    };
                }
                each_covered!(cover_into);
            }
            // A repeat wrote its one row, whose leaf the commit holds; no covered table hangs on it.
            Sealed::Repeat(_trigger) => {}
        }
        let (block, next) = tip.seal(&written, wall_root)?;
        self.put(&BlockRow::of(&block, commit.sealed.clone()))?;
        Ok(next)
    }
}
