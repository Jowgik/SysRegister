//! Builds the insert of rows.

use crate::stored::cell::Cell;
use crate::stored::insert::Insert;
use crate::stored::kind::Kind;
use crate::stored::row_column::RowColumn;
use crate::stored::stored_row::Stored;
use base::refusal::Refusal;
use sea_query::{DynIden, Expr, InsertStatement, IntoIden, PostgresQueryBuilder, Value};

impl Insert {
    /// The insert of `rows`, each row's values and then its tag's slot; each slot's leaf is made over the insert of its row alone
    /// (`crate::tag::row_leaf`), so a reader that rebuilds one row's insert finds the leaf its tag was made over.
    pub(super) fn of<S: Stored>(rows: &[S]) -> Result<Self, Refusal> {
        let mut cells: Vec<Vec<Value>> = Vec::with_capacity(rows.len());
        for row in rows {
            cells.push(row.cells()?.into_iter().map(Cell::value).collect());
        }
        let first = cells.first().ok_or(Refusal::StatementMismatch)?;
        let (single, _first) = Self::built::<S>(std::slice::from_ref(first))?;
        let mut slots = Vec::with_capacity(cells.len());
        let mut at = 0_usize;
        for values in &cells {
            at = at.checked_add(values.len()).ok_or(Refusal::StatementMismatch)?;
            slots.push((at, crate::tag::row_leaf(&single, values)?));
            at = at.checked_add(1).ok_or(Refusal::StatementMismatch)?;
        }
        let (sql, values) = Self::built::<S>(&cells)?;
        if values.len() != at {
            return Err(Refusal::StatementMismatch);
        }
        Ok(Self { sql, values, slots })
    }

    /// The text and the values of the insert of `rows` into the table of `S`, the tag's slot after each row's values.
    fn built<S: Stored>(rows: &[Vec<Value>]) -> Result<(String, Vec<Value>), Refusal> {
        let table = S::table();
        let name = table.get_table_name().ok_or(Refusal::StatementNoTable)?.clone();
        let mut columns: Vec<DynIden> = S::columns().into_iter().map(IntoIden::into_iden).collect();
        columns.push(RowColumn::Tag.into_iden());
        let mut insert = InsertStatement::new();
        let _into = insert.into_table(name).columns(columns);
        for row in rows {
            let slot = Expr::val(Cell::Absent(Kind::Leaf).value());
            let _valued = insert.values(row.iter().cloned().map(Expr::val).chain([slot])).map_err(|_mismatch| Refusal::StatementMismatch)?;
        }
        let (sql, values) = insert.build(PostgresQueryBuilder);
        Ok((sql, values.0))
    }
}
