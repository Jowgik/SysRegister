//! Builds the steps that changed the triggers table after step 5.

use crate::stored::Kind;
use crate::trigger::names::{Column, Constraint};
use sea_query::{Iden, Index, IndexCreateStatement, Table, TableAlterStatement};

/// The table's own statements, each a step of the schema.
impl Column {
    /// The step that lets one custom key stand under several triggers: the key is used by the ask it first came with and any
    /// other ask under it is a recorded refusal (founder-rulings.md#transaction, 2026-11-11, answer 4), so the key is no longer
    /// unique alone. The statement drops the constraint step 5 made.
    #[must_use]
    pub fn drop_custom_key_once() -> TableAlterStatement {
        Table::alter().table(Column::Table).drop_constraint(Iden::to_string(&Constraint::CustomKeyOncePerOrigin)).to_owned()
    }

    /// The step that holds one ask once under a custom key: the origin, the key, the hash of what it asks, the agent and the
    /// action are unique together, so the same ask twice is never two rows.
    #[must_use]
    pub fn ask_once() -> IndexCreateStatement {
        Index::create()
            .name(Iden::to_string(&Constraint::AskOnce))
            .table(Column::Table)
            .unique()
            .col(Column::Wall)
            .col(Column::Origin)
            .col(Column::CustomKey)
            .col(Column::Payload)
            .col(Column::Agent)
            .col(Column::Action)
            .to_owned()
    }

    /// The step that gives the table of `Stored::table` its time column: the table is step 5 as it was committed and keeps its
    /// statement, so the column is added by a step of its own. It is not null, with no default: a database holding triggers that
    /// have no time refuses the step rather than invent one.
    #[must_use]
    pub fn add_time() -> TableAlterStatement {
        Table::alter().table(Column::Table).add_column(Kind::Time.column(Column::Time)).to_owned()
    }

    /// The step that gives the table its transaction column, the transaction that wrote each trigger: the table keeps the
    /// statements of the steps before, so the column is added by a step of its own. It is not null, with no default: a database
    /// holding triggers that name no transaction refuses the step rather than invent one.
    #[must_use]
    pub fn add_transaction() -> TableAlterStatement {
        Table::alter().table(Column::Table).add_column(Kind::Id.column(Column::Transaction)).to_owned()
    }
}
