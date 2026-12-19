//! Gives a table its tag column.

use crate::stored::kind::Kind;
use crate::stored::row_column::RowColumn;
use sea_query::TableCreateStatement;

/// A unit's table with the tag column every table holds: the one place a table gets its tag column, so a unit builds no tag
/// column of its own.
#[must_use]
pub fn tagged(table: TableCreateStatement) -> TableCreateStatement {
    let mut tagged = table;
    let _added = tagged.col(Kind::Leaf.column(RowColumn::Tag));
    tagged
}
