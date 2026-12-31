//! The record stores of a database (founder, 2026-12-17: "we should not use file."; "files are risky. use proper db or equivalent
//! solutions"): the one sender of the statements `::store::kept` builds for a record kind kept in a table of its own. A database is had
//! from a connection (`connect`) or from the walls' own (`crate::walls::Walls::records`); a kind's table is
//! had only from the call that made it (`made`), so no record is appended to, or read from, a table not made. A `Table`
//! appends and reads, and does nothing else: no record is changed or removed through it.

use crate::migrate::{alone, shared};
use crate::refusal::Refusal;
use crate::store::{Prepared, Selected, Work};
use ::store::kept::{self, Kept, Served};
use ::store::stored::{self, Cell};
use sqlx::postgres::PgPool;
use std::marker::PhantomData;

/// The record stores' database at `url`, through at most `connections` connections.
///
/// # Errors
/// The database library's refusal, typed.
pub async fn connect(url: &str, connections: u32) -> Result<PgPool, Refusal> {
    Ok(crate::pool::options(connections).connect(url).await?)
}

/// `K`'s table in the database `pool` reaches, made when the database holds none, with each later column and each declared index the
/// table does not hold yet: the one maker of a `Table`. Make it where the database is made ready, once, not beside each record. Two
/// processes that open one database at once make it one after the other, under the migrator's lock (`migrate::alone`), since the
/// database refuses the second of two creates of one table or index that run at once.
///
/// An index is built once, the first time a build that declares it opens a table made before it; appends to the table wait while it is
/// built, and an earlier build reads and appends beside it as before.
///
/// # Errors
/// The database library's refusal, typed; the migrator's refusal of its lock.
pub async fn made<K: Kept>(pool: &PgPool) -> Result<Table<K>, Refusal> {
    let mut connection = alone(pool).await?;
    let _made = Prepared::create(&kept::create::<K>())?.bound().execute(&mut *connection).await?;
    for alter in kept::altered::<K>() {
        let _added = Prepared::alter(&alter)?.bound().execute(&mut *connection).await?;
    }
    for index in kept::indexes::<K>() {
        let _indexed = Prepared::index(&index)?.bound().execute(&mut *connection).await?;
    }
    shared(connection).await?;
    Ok(Table { pool: pool.clone(), kind: PhantomData })
}

/// The table of the record kind `K`, made: its records are appended and read back, never changed.
#[derive(Debug)]
pub struct Table<K> {
    pool: PgPool,
    kind: PhantomData<fn() -> K>,
}

impl<K> Clone for Table<K> {
    fn clone(&self) -> Self {
        Self { pool: self.pool.clone(), kind: PhantomData }
    }
}

impl<K: Kept> Table<K> {
    /// `record` appended, in one insert of its own.
    ///
    /// # Errors
    /// The kind's refusal of a value; `RowNotFound` when the database answers that it wrote no row; the database library's refusal, typed.
    pub async fn append(&self, record: &K) -> Result<(), Refusal> {
        Prepared::insert(&kept::insert(record)?)?.one_written(&self.pool).await
    }

    /// Every record, in the order they were appended.
    ///
    /// # Errors
    /// The database library's refusal, typed; the kind's refusal of a record read back.
    pub async fn every(&self) -> Result<Vec<K>, Refusal>
    where
        Refusal: From<K::Refusal>,
    {
        self.selected(Prepared::select(&kept::every::<K>())?).await
    }

    /// The records whose columns of the index at the place `by` hold `held`, value by value, in the order they were appended. The place
    /// is one of the kind's own indexes (`Kept::lookups`), so a read no index of the table serves does not compile.
    ///
    /// # Errors
    /// The database library's refusal, typed; the kind's refusal of a record read back.
    pub async fn read<P, const N: usize>(&self, by: P, held: [Cell; N]) -> Result<Vec<K>, Refusal>
    where
        K::Lookups: Served<P, K::Column, N>,
        Refusal: From<K::Refusal>,
    {
        self.selected(Prepared::select(&kept::select::<K, P, N>(by, held))?).await
    }

    /// The records `select` gives, each read back as its kind.
    async fn selected(&self, select: Selected) -> Result<Vec<K>, Refusal>
    where
        Refusal: From<K::Refusal>,
    {
        let rows = select.bound().fetch_all(&self.pool).await?;
        let mut read = Vec::with_capacity(rows.len());
        for row in rows {
            let cells = Work::cells_of(&row)?;
            read.push(K::read(&stored::Row::of(kept::names::<K>(), &cells))?);
        }
        Ok(read)
    }
}
