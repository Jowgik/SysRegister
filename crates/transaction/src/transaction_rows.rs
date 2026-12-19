//! The rows a transaction makes.

use crate::fact::Row as FactRow;
use crate::outcome::Cause;
use crate::path::Row;
use crate::transaction_unit::Transaction;

impl<C: Cause> Transaction<C> {
    /// The paths as the rows of the paths table, for the wall and the transaction that hold them.
    #[must_use]
    pub fn rows(&self) -> Vec<Row<'_>> {
        self.paths.iter().map(|path| Row::of(self.header.body.wall, self.header.body.id, path)).collect()
    }

    /// The facts as the rows of the transaction facts table.
    #[must_use]
    pub fn fact_rows(&self) -> Vec<FactRow<'_>> {
        self.facts.iter().map(|fact| FactRow::of(self.header.body.wall, self.header.body.id, fact)).collect()
    }
}
