//! The store (core-rules.md, bar 1, "its store's types offer no update and no delete"): the statements the engine sends and
//! the database transaction of a wall that sends them. It takes only an `InsertStatement` or a `SelectStatement`, the two
//! statements a unit builds, so no path of the engine can update or delete a row: a statement of another kind does not
//! compile. Every statement is built by sea-query and every value bound by `bind`; every row read back is decoded into its
//! cells and read by its unit (`store::stored::Cells`); every error of the database library is a typed `Refusal`. The
//! connections are the engine's own (`walls::Walls`).

pub mod around;
mod begin;
mod bound;
mod cell_read_back;
mod cell_sent;
mod cells;
mod checked_read;
pub mod clock;
mod ending;
mod failing_tags;
mod inserting;
mod login;
mod now;
mod one_wall;
pub mod prepared;
mod preparing;
mod reading_columns;
mod row_insert;
pub mod selected;
mod table_name;
mod tag_check;
pub mod tagged;
mod tagging;
mod unchecked_read;
pub mod unread;
mod wall_ids;
pub mod walled;
mod whole_table;
pub mod work;
mod written;

pub use around::Around;
pub use clock::Clock;
pub use prepared::Prepared;
pub use selected::Selected;
pub use tagged::Tagged;
pub use unread::Unread;
pub(crate) use wall_ids::{selected_walls, wall_ids};
pub use walled::Walled;
pub use work::Work;

use crate::bind::Param;
use crate::refusal::Refusal;
use sea_query::{DynIden, Expr, Query, TableName, TableRef};
use sqlx::postgres::types::Oid;
use sqlx::postgres::PgConnection;
use sqlx::{AssertSqlSafe, Column, Row, SqlSafeStr, SqlStr};
use base::refusal::Refusal as UnitRefusal;

impl Prepared {
    /// The name of the table a side of a typed statement names: the one reader of a table's name from sea-query's `TableRef`, for a
    /// unit's table and for the schema's steps and references alike. `TableRef` is `#[non_exhaustive]`, so a case the library adds
    /// later is refused with the others; that arm is the library's demand.
    ///
    /// # Errors
    /// `StatementNoTable` for no side, or a side that is no table.
    pub(crate) fn table_named(side: Option<&TableRef>) -> Result<DynIden, Refusal> {
        match side.ok_or(UnitRefusal::StatementNoTable)? {
            TableRef::Table(TableName(_schema, name), _alias) => Ok(name.clone()),
            TableRef::SubQuery(..) | TableRef::ValuesList(..) | TableRef::FunctionCall(..) => Err(UnitRefusal::StatementNoTable.into()),
            _unlisted => Err(UnitRefusal::StatementNoTable.into()),
        }
    }

    /// The text of a statement as the database library takes it, the one place the engine states to it that a text it built is safe
    /// (`sqlx::AssertSqlSafe`). It holds because the text is one of the engine's fixed statement shapes (design.md E6): sea-query's own
    /// rendering of a typed statement, or a statement of `store::policy`; a value a caller gives is bound (`binding`), never written in it.
    /// Public for a statement sent around the engine, as a check that tampers with a row sends it: the text goes to the library alone, and
    /// no `Prepared` is made of it, so the store still takes no update and no delete.
    #[must_use]
    pub fn checked(sql: String) -> SqlStr {
        AssertSqlSafe(sql).into_sql_str()
    }

    pub(crate) fn binding(sql: &str, params: impl Iterator<Item = Param>) -> sqlx::query::Query<'_, sqlx::postgres::Postgres, sqlx::postgres::PgArguments> {
        params.fold(sqlx::query(Self::checked(sql.to_owned())), |query, param| param.bind(query))
    }
}

/// The database's time on `connection`: `CURRENT_TIMESTAMP` (PostgreSQL 17, 9.9.5), in microseconds since 1970-01-01 UTC. It is the
/// time of every act a batch holds (Decided 2026-11-13d, founder-rulings.md#the-test: "db time."). A `timestamptz` is sent as an
/// `int8` of microseconds since 2000-01-01 UTC (PostgreSQL 17, `timestamp_send`), which sqlx decodes as an `i64`; the column's type
/// is checked first.
///
/// # Errors
/// The database library's refusal; `StoredKindMismatch` when the column is not a `timestamptz`; `ClockBeyondRange` past an `i64` of
/// microseconds; `TimeBeforeEpoch` before 1970.
pub(crate) async fn database_time(connection: &mut PgConnection) -> Result<i64, Refusal> {
    /// The type `timestamptz` by its object id, as PostgreSQL 17 fixes it (`pg_type.dat`, oid 1184).
    const TIMESTAMPTZ: Oid = Oid(1184);
    /// 2000-01-01 UTC, PostgreSQL's epoch, in microseconds since 1970-01-01 UTC.
    const POSTGRES_EPOCH: i64 = 946_684_800_000_000;
    let select = Prepared::select(&Query::select().expr(Expr::current_timestamp()).to_owned())?;
    let row = select.bound().fetch_one(connection).await?;
    let column = row.try_column(0)?;
    if column.type_info().oid() != Some(TIMESTAMPTZ) {
        return Err(UnitRefusal::StoredKindMismatch.into());
    }
    let since = row.try_get_unchecked::<i64, usize>(0)?;
    let micros = since.checked_add(POSTGRES_EPOCH).ok_or(UnitRefusal::ClockBeyondRange)?;
    Ok(base::time::parse(micros)?)
}
