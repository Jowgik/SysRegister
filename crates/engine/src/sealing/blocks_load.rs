//! Reads a wall's blocks from the store.

use super::block::BlockRow;
use super::block_names::BlockColumn;
use super::blocks::Blocks;
use crate::refusal::Refusal;
use crate::store::{Prepared, Selected, Work};
use base::id::Uuid;
use base::mark::Read;
use sea_query::{Order, Query};
use store::stored::{Cells, Stored};
use store::wall;

impl BlockRow {
    /// The select of the wall's blocks, the lowest number first.
    fn of_wall(wall: Uuid) -> Result<Selected, Refusal> {
        Prepared::select(
            &Query::select()
                .columns(Self::columns())
                .from(BlockColumn::Table)
                .and_where(wall::holds(wall, BlockColumn::Wall))
                .order_by(BlockColumn::Sequence, Order::Asc)
                .to_owned(),
        )
    }
}

impl Blocks {
    /// Every block and entry of `wall`, read for the seal's verification, which names a changed row and uses none of them, so
    /// no tag is checked (`Work::select_readable`).
    ///
    /// # Errors
    /// The database's refusal, the seal's refusal of a stored block, or the store's refusal of the number of a block its unit
    /// cannot read.
    pub(crate) async fn read(work: &mut Work) -> Result<Self, Refusal> {
        let wall = work.wall();
        let (rows, unread): (Vec<BlockRow<Read>>, _) = work.select_carrying(BlockRow::of_wall(wall)?, BlockColumn::Sequence).await?;
        let mut blocks = Self::of(wall, rows)?;
        // A block its unit cannot read is named by its number (`BlockChanged`); a block whose number cannot be read either can be
        // named by nothing the seal holds, so the read is refused with the store's own refusal of that cell, never left out.
        for row in unread {
            blocks.unreadable.push(row.carried(BlockColumn::Sequence)?.int(&BlockColumn::Sequence)?);
        }
        Ok(blocks)
    }
}
