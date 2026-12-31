//! A record store in a database (founder, 2026-12-17: "we should not use file."; "files are risky. use proper db or equivalent
//! solutions"): the one owner of the statements of a record kind kept in a table of its own, appended to and read back, never
//! changed. A kind states its table's name, its columns and the indexes its records are read by (`Kept`); this module builds the
//! statements every kept table has, by sea-query (ban 13, design.md E6): its create, its indexes, the insert of one record, and the
//! selects of its records, in the order they were appended. It builds no statement that changes or removes a record, so a kept table is
//! append-only by its type: the engine, the one sender (`engine::kept`), is given nothing else to send.
//!
//! Every select is served by an index: `every` by the table's primary key, and each read by value by an index the kind declares, which
//! the read names by its place in `Kept::lookups` (`Served`).
//!
//! Every kept table holds `ORDER` first, a number the database draws for each record as it is inserted, so the records are read
//! back in the order they were appended, as the lines of a file were read. A kept table is not a table of the sealed record: its
//! rows carry no tag (design.md E4 covers the record's own rows), and it is made by its own create, never by the engine's schema
//! steps.

pub mod lookup;

pub use lookup::{First, Lookups, Second, Served};

use crate::stored::{Cell, Cells, Kind};
use crate::table;
use base::refusal::Refusal;
use lookup::sealed::{Declared, Placed};
use sea_query::{
    Alias, ColumnDef, Expr, ExprTrait, Iden, Index, IndexCreateStatement, InsertStatement, Order, Query, SelectStatement, Table, TableAlterStatement,
    TableCreateStatement,
};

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

    /// The indexes the kind's records are read by value through: a tuple of none, one or two, each an array of the kind's columns.
    type Lookups: Lookups<Self::Column>;

    /// The table: one table a kind, its name held by `table::Kept`.
    const TABLE: table::Kept;

    /// Every index of the table but its primary key, the one place they are declared: each read by value names one of them.
    /// `ORDER` follows an index's columns, so what it finds is read in the order appended.
    fn lookups() -> Self::Lookups;

    /// The kind's columns, in the order of `cells`.
    fn columns() -> Vec<Column<Self::Column>>;

    /// The columns added after the table was first made, each made absent by a later open when the database holds the table already.
    fn added_columns() -> Vec<Column<Self::Column>>;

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
    let _named = table.table(K::TABLE).if_not_exists();
    let _order = table.col(ColumnDef::new(Alias::new(ORDER)).big_integer().not_null().auto_increment().primary_key());
    for column in K::columns() {
        let def = match column.held {
            Held::Always => column.kind.column(column.name),
            Held::MayBeAbsent => column.kind.absent_column(column.name),
        };
        let _added = table.col(def);
    }
    table
}

/// The alterations that add each of `K`'s added columns when the database's table does not hold it yet: a fresh create holds every
/// column, and an older table gains the later ones without a schema step of the sealed record.
#[must_use]
pub fn altered<K: Kept>() -> Vec<TableAlterStatement> {
    K::added_columns()
        .into_iter()
        .map(|column| {
            let def = match column.held {
                Held::Always => column.kind.column(column.name),
                Held::MayBeAbsent => column.kind.absent_column(column.name),
            };
            Table::alter().table(K::TABLE).add_column_if_not_exists(def).to_owned()
        })
        .collect()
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
    let _into = insert.into_table(K::TABLE).columns(names);
    let _valued = insert.values(values.into_iter().map(Cell::value).map(Expr::val)).map_err(|_mismatch| Refusal::StatementMismatch)?;
    Ok(insert)
}

/// The create of each index `K` declares, made only when it is not there, so a table made before an index was declared gains it on a
/// later open and one that holds it is left as it is. Each holds its columns and then `ORDER`, and is named by the table and its columns.
/// None is unique: an index of a kept table serves reads and refuses no record.
#[must_use]
pub fn indexes<K: Kept>() -> Vec<IndexCreateStatement> {
    K::lookups()
        .each()
        .into_iter()
        .map(|columns| {
            let named: Vec<&str> = columns.iter().map(Iden::unquoted).collect();
            let mut index = Index::create();
            let _named = index.name(format!("{}_by_{}", K::TABLE.name(), named.join("_"))).if_not_exists().table(K::TABLE);
            for column in columns {
                let _found = index.col(column);
            }
            let _ordered = index.col(Alias::new(ORDER));
            index
        })
        .collect()
}

/// The select of `K`'s records in the order they were appended, with no condition: the start every read of records is built from.
fn records<K: Kept>() -> SelectStatement {
    let mut select = Query::select();
    let _read = select.columns(names::<K>()).from(K::TABLE).order_by(Alias::new(ORDER), Order::Asc);
    select
}

/// The select of every record of `K`, in the order they were appended: the whole table, walked by its primary key.
#[must_use]
pub fn every<K: Kept>() -> SelectStatement {
    records::<K>()
}

/// The select of `K`'s records whose columns of the index at the place `by` hold `held`, value by value, in the order they were appended.
#[must_use]
pub fn select<K: Kept, P, const N: usize>(by: P, held: [Cell; N]) -> SelectStatement
where
    K::Lookups: Served<P, K::Column, N>,
{
    let columns = K::lookups().at(by);
    let mut select = records::<K>();
    for (column, value) in columns.into_iter().zip(held) {
        let _held = select.and_where(Expr::col(column).eq(value.value()));
    }
    select
}

/// The select of `K`'s records whose first column of the index at the place `by` holds `held` and whose second is at or after `from`, in
/// the order they were appended.
#[must_use]
pub fn select_from<K: Kept, P>(by: P, held: Cell, from: Cell) -> SelectStatement
where
    K::Lookups: Served<P, K::Column, 2>,
{
    let [of, bounded] = K::lookups().at(by);
    let mut select = records::<K>();
    let _held = select.and_where(Expr::col(of).eq(held.value())).and_where(Expr::col(bounded).gte(from.value()));
    select
}

/// The select of each value, once, that the second column of the index at the place `by` holds among `K`'s records whose first column is
/// at or after `from`: every column it reads is in the index.
#[must_use]
pub fn named_from<K: Kept, P>(by: P, from: Cell) -> SelectStatement
where
    K::Lookups: Served<P, K::Column, 2>,
{
    let [bounded, named] = K::lookups().at(by);
    Query::select().distinct().column(named).from(K::TABLE).and_where(Expr::col(bounded).gte(from.value())).to_owned()
}
