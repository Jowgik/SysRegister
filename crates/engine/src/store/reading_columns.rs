//! The columns a select reads its rows by.

use super::prepared::Prepared;
use super::selected::Selected;
use crate::refusal::Refusal;
use sea_query::{DynIden, IntoIden, PostgresQueryBuilder};
use store::stored::{RowColumn, Stored};

impl Selected {
    /// This select reading the columns of `S` in the order of `S::columns()`, the one order of a row's cells, and then the
    /// columns `after`, each of the table of `S`: the engine sets the columns of every select a row is read back by, whatever
    /// the statement named, so a cell's place is its column's place and no column is found by its name (`store::stored::Row`).
    pub(super) fn columns_of<S: Stored>(&self, after: Vec<DynIden>) -> Result<Self, Refusal> {
        let table = Prepared::table_of::<S>()?;
        let mut statement = self.statement.clone();
        let own = S::columns().into_iter().map(IntoIden::into_iden);
        let _cleared = statement.clear_selects();
        let _columns = statement.columns(own.chain(after).map(|column| (table.clone(), column)));
        let (sql, values) = statement.build(PostgresQueryBuilder);
        Ok(Self { prepared: Prepared::of(sql, values.0)?, statement })
    }

    /// This select reading the cells of `S` and then the row's wall and its tag, so every row it reads can be checked: the
    /// wall at the place after the row's own cells, the tag after it (`Work::held`).
    pub(crate) fn with_tag_of<S: Stored>(&self) -> Result<Self, Refusal> {
        self.columns_of::<S>(vec![RowColumn::Wall.into_iden(), RowColumn::Tag.into_iden()])
    }
}
