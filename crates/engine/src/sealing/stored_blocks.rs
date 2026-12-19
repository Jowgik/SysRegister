//! Makes the seal's stored blocks from the rows of the blocks table.

use super::block::BlockRow;
use crate::refusal::Refusal;
use base::mark::Read;
use seal::block::Stored as StoredBlock;

impl BlockRow<Read> {
    /// The blocks the rows make, in the order the rows are given.
    ///
    /// # Errors
    /// `BlockWithoutEntries` for a block with no entry; the seal's refusal of a stored block.
    pub(crate) fn stored(rows: Vec<Self>) -> Result<Vec<StoredBlock>, Refusal> {
        let mut blocks = Vec::with_capacity(rows.len());
        for row in rows {
            blocks.push(StoredBlock::parse(row.wall, row.sequence, row.previous, row.wall_root, row.entries.into_iter().collect(), row.head)?);
        }
        Ok(blocks)
    }
}
