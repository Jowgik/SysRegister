//! Reads when each block was committed.

use super::commit::Commit;
use super::table::Read;
use crate::cause::Cause;
use crate::refusal::Refusal;
use crate::repeat::{RepeatColumn, RepeatRow};
use crate::sealing::Blocks;
use crate::walls::Walls;
use crate::writer::Writer;
use store::transaction::Column as TransactionColumn;

impl Walls {
    /// When each block the wall committed at or before `date` was committed: an act's block at its transaction header's time, a
    /// repeat's block at the repeat's time (`sealing::Sealed`). A transaction or a repeat no block seals yet is not listed.
    ///
    /// # Errors
    /// The abstract unit's `TimeBeforeEpoch` for a date before 1970; the database's refusal and the refusal of a row whose tag fails.
    pub(super) async fn committed(&self, by: &Writer, blocks: &Blocks, date: i64) -> Result<Vec<Commit>, Refusal> {
        let headers: Vec<transaction::Header<Cause, base::mark::Read>> =
            self.select(by, &Read::<transaction::Header<Cause, base::mark::Read>>::of()?.at_most(TransactionColumn::Time, date)?).await?;
        let repeats: Vec<RepeatRow<base::mark::Read>> = self.select(by, &Read::<RepeatRow<base::mark::Read>>::of()?.at_most(RepeatColumn::Time, date)?).await?;
        let mut committed = Vec::with_capacity(headers.len().saturating_add(repeats.len()));
        for header in &headers {
            if let Some(sequence) = blocks.sealing(header.id()) {
                committed.push(Commit::of(sequence, header.time()));
            }
        }
        for repeat in &repeats {
            if let Some(sequence) = blocks.repeat_sealing(repeat.trigger()) {
                committed.push(Commit::of(sequence, repeat.time()));
            }
        }
        Ok(committed)
    }
}
