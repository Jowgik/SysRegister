//! The names the transactions table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The table of transactions and its columns: an enum, so no column is named by loose text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Column {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The transaction's id.
    Id,
    /// The trigger it was made under.
    Trigger,
    /// Why.
    Reason,
    /// The writer's time.
    Time,
    /// The name of the kind the transaction is realized under.
    Kind,
    /// The version of that kind.
    KindVersion,
    /// The refusal's number, the digits of its code: present exactly when the transaction was refused, so the outcome is the
    /// presence of this column and is stored nowhere else.
    Refusal,
    /// The refusal's pass path (`base::Passed::passage_bytes`), which names the table that owns the number: present exactly when
    /// `Refusal` is (`Constraint::RefusalWithPath`).
    RefusalPath,
    /// The transaction's leaf.
    Leaf,
}

impl Iden for Column {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::Transactions.name(),
            Self::Wall => shared::WALL,
            Self::Id => "id",
            Self::Trigger => "trigger_id",
            Self::Reason => "reason",
            Self::Time => "at",
            Self::Kind => "kind",
            Self::KindVersion => "kind_version",
            Self::Refusal => "refusal_code",
            Self::RefusalPath => "refusal_path",
            Self::Leaf => shared::LEAF,
        }
    }
}

/// The names of the transactions table's keys and checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraint {
    /// A transaction within its wall.
    Key,
    /// A transaction's trigger exists.
    Trigger,
    /// A refusal's number and its pass path are held together or not at all.
    RefusalWithPath,
}

impl Iden for Constraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "transactions_key",
            Self::Trigger => "transactions_trigger",
            Self::RefusalWithPath => "transactions_refusal_with_path",
        }
    }
}
