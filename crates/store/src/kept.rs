//! A record store in a database (founder, 2026-12-17: "we should not use file."; "files are risky. use proper db or equivalent
//! solutions"): the one owner of the statements of a record kind kept in a table of its own, appended to and read back, never
//! changed. A kind states its table's name and its columns (`Kept`); this module builds the three statements every kept table has,
//! by sea-query (ban 13, design.md E6): its create, the insert of one record, and the select of the records that hold given values,
//! in the order they were appended. It builds no statement that changes or removes a record, so a kept table is append-only by its
//! type: the engine, the one sender (`engine::kept`), is given nothing else to send.
//!
//! Every kept table holds `ORDER` first, a number the database draws for each record as it is inserted, so the records are read
//! back in the order they were appended, as the lines of a file were read. A kept table is not a table of the sealed record: its
//! rows carry no tag (design.md E4 covers the record's own rows), and it is made by its own create, never by the engine's schema
//! steps.

use crate::stored::{Cell, Cells, Kind};
use base::refusal::Refusal;
use sea_query::{Alias, ColumnDef, Expr, ExprTrait, Iden, InsertStatement, Order, Query, SelectStatement, Table, TableCreateStatement};

/// The column every kept table holds before its kind's own: the order the records were appended in, drawn by the database.
pub const ORDER: &str = "kept_order";

/// Whether a record states a value in a column always, or may state it absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Held {
    /// Every record states a value.
    Always,
    /// A record may state the value absent (`Cell::Absent`): only where absence is a fact the kind states.
    MayBeAbsent,
}

/// One column of a kept table: its name, the kind of value it holds and whether a record may leave it absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column<C> {
    name: C,
    kind: Kind,
    held: Held,
}

impl<C> Column<C> {
    /// A column every record states a value in.
    #[must_use]
    pub const fn always(name: C, kind: Kind) -> Self {
        Self { name, kind, held: Held::Always }
    }

    /// A column a record may leave absent.
    #[must_use]
    pub const fn may_be_absent(name: C, kind: Kind) -> Self {
        Self { name, kind, held: Held::MayBeAbsent }
    }

    /// The column's name.
    #[must_use]
    pub const fn name(&self) -> &C {
        &self.name
    }
}

/// A record kind kept in a table of its own: the table's name, its columns, a record's values and a record read back.
pub trait Kept: Sized {
    /// The kind's names for its columns: an enum, so no column is named by loose text.
    type Column: Iden + Clone + PartialEq + 'static;

    /// The refusal a record read back gives: it holds the store's own refusal of a cell.
    type Refusal: From<Refusal> + std::fmt::Debug;

    /// The table's name: one table a kind, named once.
    const TABLE: &'static str;

    /// The kind's columns, in the order of `cells`.
    fn columns() -> Vec<Column<Self::Column>>;

    /// The record's values, in the order of `columns`.
    ///
    /// # Errors
    /// A refusal when a value cannot be stored.
    fn cells(&self) -> Result<Vec<Cell>, Refusal>;

    /// The record read back, its cells read in the order of `columns`.
    ///
    /// # Errors
    /// The kind's refusal when a cell is missing, null, of another kind, or holds a value the kind refuses.
    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal>;
}

/// The names of `K`'s columns, in the order of its records' cells: the columns every select reads and every insert writes.
#[must_use]
pub fn names<K: Kept>() -> Vec<K::Column> {
    K::columns().into_iter().map(|column| column.name).collect()
}

/// The create of `K`'s table, made only when it is not there: `ORDER`, drawn by the database, then the kind's columns.
#[must_use]
pub fn create<K: Kept>() -> TableCreateStatement {
    let mut table = Table::create();
    let _named = table.table(Alias::new(K::TABLE)).if_not_exists();
    let _order = table.col(ColumnDef::new(Alias::new(ORDER)).big_integer().not_null().auto_increment().primary_key());
    for column in K::columns() {
        let def = match column.held {
            Held::Always => column.kind.column(column.name),
            Held::MayBeAbsent => column.kind.absent_column(column.name),
        };
        let _added = table.col(def);
    }
    table.to_owned()
}

/// The insert of `record` into `K`'s table; its `ORDER` is drawn by the database.
///
/// # Errors
/// The kind's refusal of a value; `StatementMismatch` when the record's values and the kind's columns differ in number.
pub fn insert<K: Kept>(record: &K) -> Result<InsertStatement, Refusal> {
    let names = names::<K>();
    let values = record.cells()?;
    if values.len() != names.len() {
        return Err(Refusal::StatementMismatch);
    }
    let mut insert = Query::insert();
    let _into = insert.into_table(Alias::new(K::TABLE)).columns(names);
    let _valued = insert.values(values.into_iter().map(Cell::value).map(Expr::val)).map_err(|_mismatch| Refusal::StatementMismatch)?;
    Ok(insert.to_owned())
}

/// The select of `K`'s records whose column holds the value beside it, for every pair of `held`, in the order they were appended.
#[must_use]
pub fn select<K: Kept>(held: Vec<(K::Column, Cell)>) -> SelectStatement {
    let mut select = Query::select();
    let _read = select.columns(names::<K>()).from(Alias::new(K::TABLE));
    for (column, value) in held {
        let _held = select.and_where(Expr::col(column).eq(value.value()));
    }
    let _ordered = select.order_by(Alias::new(ORDER), Order::Asc);
    select.to_owned()
}
