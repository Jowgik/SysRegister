//! Where a line stands in a statement.

use crate::record::state::VersionColumn;
use sea_query::{DynIden, IntoIden};

/// Where a line and its unit's version stand in a statement: the names the statement reads the line's columns and its version's
/// columns by. A statement that reads the table once names them by the tables' own names (`Named::own`); a statement that reads
/// the same table more than once names each reading by an alias.
#[derive(Debug, Clone)]
pub struct Named {
    pub(super) line: DynIden,
    pub(super) version: DynIden,
}

impl Named {
    /// A line read as its table's own name, and its version as the versions table's own name.
    #[must_use]
    pub fn own(table: DynIden) -> Self {
        Self { line: table, version: VersionColumn::Table.into_iden() }
    }

    /// A line read under the alias `line`, and its unit's version under the alias `version`.
    #[must_use]
    pub fn aliased(line: DynIden, version: DynIden) -> Self {
        Self { line, version }
    }
}
