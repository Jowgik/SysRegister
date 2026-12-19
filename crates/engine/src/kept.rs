//! The record stores of a database (founder, 2026-12-17: "we should not use file."; "files are risky. use proper db or equivalent
//! solutions"): the one sender of the statements `::store::kept` builds for a record kind kept in a table of its own. A database is had
//! from a connection (`connect`) or from the walls' own (`crate::walls::Walls::records`); a kind's table is
//! had only from the call that made it (`made`), so no record is appended to, or read from, a table not made. A `Table`
//! appends and reads, and does nothing else: no record is changed or removed through it.

use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use ::store::kept::{self, Kept};
use ::store::stored::{self, Cell};
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::marker::PhantomData;

/// The record stores' database at `url`, through at most `connections` connections.
///
/// # Errors
/// The database library's refusal, typed.
pub async fn connect(url: &str, connections: u32) -> Result<PgPool, Refusal> {
    Ok(PgPoolOptions::new().max_connections(connections).connect(url).await?)
}

/// `K`'s table in the database `pool` reaches, made when the database holds none: the one maker of a `Table`. Make it where the
/// database is made ready, once, not beside each record: two creates of one table at once are refused by the database.
///
/// # Errors
/// The database library's refusal, typed.
pub async fn made<K: Kept>(pool: &PgPool) -> Result<Table<K>, Refusal> {
    let _made = Prepared::create(&kept::create::<K>())?.bound().execute(pool).await?;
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
    /// The kind's refusal of a value; the database library's refusal, typed.
    pub async fn append(&self, record: &K) -> Result<(), Refusal> {
        let _appended = Prepared::insert(&kept::insert(record)?)?.bound().execute(&self.pool).await?;
        Ok(())
    }

    /// The records whose column holds the value beside it, for every pair of `held`, in the order they were appended.
    ///
    /// # Errors
    /// The database library's refusal, typed; the kind's refusal of a record read back.
    pub async fn read(&self, held: Vec<(K::Column, Cell)>) -> Result<Vec<K>, Refusal>
    where
        Refusal: From<K::Refusal>,
    {
        let rows = Prepared::select(&kept::select::<K>(held))?.bound().fetch_all(&self.pool).await?;
        let mut read = Vec::with_capacity(rows.len());
        for row in rows {
            let cells = Work::cells_of(&row)?;
            read.push(K::read(&stored::Row::of(kept::names::<K>(), &cells))?);
        }
        Ok(read)
    }
}
