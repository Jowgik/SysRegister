//! Builds the step that changed the actions table after step 19.

use crate::action::names::Column;
use crate::stored::Kind;
use sea_query::{Table, TableAlterStatement};

/// The table's own statements, each a step of the schema.
impl Column {
    /// The step that gives the table of `Stored::table` its transaction column: the table is step 19 as it was committed and keeps
    /// its statement, so the column is added by a step of its own. It is not null, with no default: a database holding actions
    /// that name no transaction refuses the step rather than invent one.
    #[must_use]
    pub fn add_transaction() -> TableAlterStatement {
        Table::alter().table(Column::Table).add_column(Kind::Id.column(Column::Transaction)).to_owned()
    }
}
