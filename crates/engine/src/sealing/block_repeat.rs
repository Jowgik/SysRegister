//! The reference of a repeat's block to its repeat.

use super::block::BlockRow;
use super::block_names::{BlockColumn, BlockConstraint};
use crate::repeat::RepeatColumn;
use sea_query::{Iden, TableForeignKey};

impl BlockRow {
    /// The reference of a repeat's block to its repeat: added once the repeats table is made (schema step 42), since the
    /// blocks table is made before it.
    #[must_use]
    pub fn repeat_reference() -> TableForeignKey {
        TableForeignKey::new()
            .name(Iden::to_string(&BlockConstraint::Repeat))
            .from_tbl(BlockColumn::Table)
            .from_col(BlockColumn::Wall)
            .from_col(BlockColumn::Repeat)
            .to_tbl(RepeatColumn::Table)
            .to_col(RepeatColumn::Wall)
            .to_col(RepeatColumn::Trigger)
            .to_owned()
    }
}
