//! Seals a batch.

use super::applying::Applying;
use crate::refusal::Refusal;
use crate::sealing::Commit;
use crate::sheet::Sheet;
use crate::wall_path::PathRow;
use store::stored::Sink;

impl Applying {
    /// The end of a batch, inside its database transaction: the wall's root takes the versions every act of the batch made in
    /// one update, the path it changed is written once, under the transaction of the batch's last act that made a version, and
    /// each commit of the batch is sealed under the batch's root, in order, after the tip (docs/design.md, 4.6: "persists the
    /// changed paths once per batch"; section 6, steps 8 and 9; section 8: "One level-tree update and one root per batch").
    /// The units a refused move of the batch names are sealed in the wall's log of them, after its own tip.
    /// A batch that writes an act writes the counts of unproven attempts with it, one row for each refusal that had any
    /// (Decided 2026-11-15c); the writer puts the counts back when the batch is rolled back.
    pub(super) fn close(&mut self, sheet: &mut Sheet, sealing: &[Commit]) -> Result<(), Refusal> {
        if !sealing.is_empty() {
            for row in self.attempts.taken() {
                sheet.put(&row)?;
            }
        }
        match self.memory.apply_staged()? {
            crate::memory::Rooted::Changed(by, applied) => {
                for row in &PathRow::made(self.wall, by, &applied)? {
                    sheet.put(row)?;
                }
            }
            crate::memory::Rooted::Unchanged => {}
        }
        let root = self.memory.wall_root().root();
        for commit in sealing {
            self.tip.blocks = sheet.seal(&self.tip.blocks, commit, root)?;
            self.tip.refusals = sheet.seal_units(&self.tip.refusals, commit, root)?;
        }
        Ok(())
    }
}
