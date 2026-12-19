//! The names the blocks table is written with.

use sea_query::Iden;
use seal::table::Table as SealTable;
use store::stored::shared;

/// The names of the blocks table's columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BlockColumn {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The commit's number in the wall.
    Sequence,
    /// The transaction the block seals, absent for a repeat's block.
    Tx,
    /// The repeat the block seals, by its trigger, absent for an act's block.
    Repeat,
    /// The previous block's head, absent for the first block.
    Previous,
    /// The block's head.
    Head,
    /// The wall's root after the commit.
    WallRoot,
    /// How many leaves the commit wrote in the table, absent where it wrote none.
    Count(SealTable),
    /// The Merkle root of those leaves, absent where the commit wrote none.
    Root(SealTable),
}

impl Iden for BlockColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => store::table::Unsealed::SealBlocks.name(),
            Self::Wall => shared::WALL,
            Self::Sequence => "sequence",
            Self::Tx => shared::TX,
            Self::Repeat => "repeat_trigger",
            Self::Previous => "previous",
            Self::Head => "head",
            Self::WallRoot => "wall_root",
            Self::Count(table) => table.count_column(),
            Self::Root(table) => table.root_column(),
        }
    }
}

/// The names of the blocks table's keys and checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockConstraint {
    /// A block within its wall.
    Key,
    /// A transaction is sealed by one block.
    TransactionOnce,
    /// A block names a transaction of its wall.
    Transaction,
    /// A repeat is sealed by one block.
    RepeatOnce,
    /// A block names a repeat of its wall.
    Repeat,
    /// A block names a transaction or a repeat, never both and never neither.
    SealsOne,
    /// A number starts at 1.
    SequenceFromOne,
    /// The first block has no previous head and every later block has one.
    PreviousExactlyAfterTheFirst,
    /// A block holds a count and a root for at least one table.
    AnyEntry,
    /// A table's count and root are both present or both absent.
    EntryWhole(SealTable),
    /// A table's count is one or more where present.
    CountPositive(SealTable),
}

impl Iden for BlockConstraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "seal_blocks_key",
            Self::TransactionOnce => "seal_blocks_transaction_once",
            Self::Transaction => "seal_blocks_transaction",
            Self::RepeatOnce => "seal_blocks_repeat_once",
            Self::Repeat => "seal_blocks_repeat",
            Self::SealsOne => "seal_blocks_seals_one",
            Self::SequenceFromOne => "seal_blocks_sequence_from_one",
            Self::PreviousExactlyAfterTheFirst => "seal_blocks_previous_exactly_after_the_first",
            Self::AnyEntry => "seal_blocks_any_entry",
            Self::EntryWhole(table) => table.whole_check(),
            Self::CountPositive(table) => table.positive_check(),
        }
    }
}
