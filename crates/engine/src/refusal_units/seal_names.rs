//! The names of the refusal seals table's columns, keys and checks.

use sea_query::Iden;
use store::stored::shared;

/// The names of the refusal seals table's columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RefusalSealColumn {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The row's number in the wall's log, from 1.
    Number,
    /// The transaction of the refusal whose units the row seals.
    Tx,
    /// The head of the row before, absent for the first.
    Previous,
    /// The row's head.
    Head,
    /// The wall's root after the batch of the refusal.
    WallRoot,
    /// How many units the refusal names.
    Units,
    /// The Merkle root of their leaves.
    UnitsRoot,
}

impl Iden for RefusalSealColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => store::table::Unsealed::RefusalSeals.name(),
            Self::Wall => shared::WALL,
            Self::Number => "number",
            Self::Tx => shared::TX,
            Self::Previous => "previous",
            Self::Head => "head",
            Self::WallRoot => "wall_root",
            Self::Units => "units",
            Self::UnitsRoot => "units_root",
        }
    }
}

/// The names of the refusal seals table's keys and checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusalSealConstraint {
    /// A row within its wall's log.
    Key,
    /// A refusal is sealed by one row.
    TransactionOnce,
    /// A row names a transaction of its wall.
    Transaction,
    /// A number starts at 1.
    NumberFromOne,
    /// The first row has no previous head and every later row has one.
    PreviousExactlyAfterTheFirst,
    /// A row seals at least one unit.
    UnitsPositive,
}

impl Iden for RefusalSealConstraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "refusal_seals_key",
            Self::TransactionOnce => "refusal_seals_transaction_once",
            Self::Transaction => "refusal_seals_transaction",
            Self::NumberFromOne => "refusal_seals_number_from_one",
            Self::PreviousExactlyAfterTheFirst => "refusal_seals_previous_exactly_after_the_first",
            Self::UnitsPositive => "refusal_seals_units_positive",
        }
    }
}
