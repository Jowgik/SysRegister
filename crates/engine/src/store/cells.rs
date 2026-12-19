//! A database row decoded into its cells.

use super::work::Work;
use crate::refusal::Refusal;
use base::refusal::Refusal as UnitRefusal;
use sqlx::postgres::{PgColumn, PgRow, Postgres};
use sqlx::{Column, Row, Type};
use store::stored::{Cell, Kind};

impl Work {
    /// A row's cells in the order the select named its columns, each by its place: no column's name is read.
    pub(crate) fn cells_of(row: &PgRow) -> Result<Vec<Cell>, Refusal> {
        let mut cells: Vec<Cell> = Vec::with_capacity(row.len());
        for column in row.columns() {
            cells.push(Self::cell(row, column)?);
        }
        Ok(cells)
    }

    /// One column of a row as the kind its Postgres type stores: bytes, a whole number, a yes or no, text, or the absence
    /// of one of them. A column of any other type is `StoredKindMismatch`: no unit stores one. A value the library cannot
    /// decode is the library's own refusal, with its cause (`Refusal::of_sqlx`), never folded into another.
    fn cell(row: &PgRow, column: &PgColumn) -> Result<Cell, Refusal> {
        let stored = column.type_info();
        let at = column.ordinal();
        if <Vec<u8> as Type<Postgres>>::compatible(stored) {
            return Ok(match row.try_get::<Option<Vec<u8>>, usize>(at)? {
                Some(bytes) => Cell::Bytes(bytes),
                None => Cell::Absent(Kind::Bytes),
            });
        }
        if <i64 as Type<Postgres>>::compatible(stored) {
            return Ok(match row.try_get::<Option<i64>, usize>(at)? {
                Some(number) => Cell::Int(number),
                None => Cell::Absent(Kind::Int),
            });
        }
        if <bool as Type<Postgres>>::compatible(stored) {
            return Ok(match row.try_get::<Option<bool>, usize>(at)? {
                Some(flag) => Cell::Flag(flag),
                None => Cell::Absent(Kind::Flag),
            });
        }
        if <String as Type<Postgres>>::compatible(stored) {
            return Ok(match row.try_get::<Option<String>, usize>(at)? {
                Some(text) => Cell::Text(text),
                None => Cell::Absent(Kind::Text),
            });
        }
        Err(UnitRefusal::StoredKindMismatch.into())
    }
}
