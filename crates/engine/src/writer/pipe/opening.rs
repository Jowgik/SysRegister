//! Opening a pipe over a pool.

use super::in_flight::Pipe;
use super::progress::Progress;
use crate::refusal::Refusal;
use crate::schema::References;
use base::limits::{WALL_CONNECTION_INBOX_BATCHES, WALL_CONNECTION_REPORTS, WALL_WRITER_CONNECTIONS};
use sqlx::postgres::PgPool;
use std::collections::BTreeMap;
use tokio::sync::mpsc;

/// How many reports of ended batches the decider's channel holds: `WALL_CONNECTION_REPORTS` for each connection at most, worked out
/// by the compiler, so a product past range is a build error and never a value at run time.
const REPORTS: usize = WALL_WRITER_CONNECTIONS * WALL_CONNECTION_REPORTS;

/// The id of the first batch a pipe sends: an id of 0 is no batch, so the batch before the first is 0, committed by no one.
const FIRST: u64 = 1;

impl Pipe {
    /// A pipe over `pool` with `WALL_WRITER_CONNECTIONS` connections at most (fewer for a pool that holds fewer), each served by a task of its own that takes a connection when it has a
    /// batch and keeps it while batches go on.
    ///
    /// # Errors
    /// `StatementMismatch` when the schema's references cannot be read; `PoolAllowsNoConnection` (JG668) for a pool that allows no connection.
    pub(in crate::writer) fn new(pool: &PgPool) -> Result<Self, Refusal> {
        let writers = Self::places(pool);
        if writers.is_empty() {
            return Err(Refusal::PoolAllowsNoConnection);
        }
        let (reports, done) = mpsc::channel(REPORTS);
        let mut asks = Vec::with_capacity(writers.len());
        let mut tasks = Vec::with_capacity(writers.len());
        for writer in writers {
            let (ask, inbox) = mpsc::channel(WALL_CONNECTION_INBOX_BATCHES);
            tasks.push(tokio::spawn(Self::work(writer, pool.clone(), inbox, reports.clone())));
            asks.push(ask);
        }
        Ok(Self { free: (0..asks.len()).collect(), asks, tasks, done, flight: BTreeMap::new(), order: Progress::begin(FIRST)?, next: FIRST, run: FIRST, references: References::of_schema()? })
    }

    /// The places of the writers over `pool`, the one definition of their count: one writer for each connection the pool allows,
    /// up to `WALL_WRITER_CONNECTIONS`, so the places stop at whichever count is reached first.
    fn places(pool: &PgPool) -> Vec<usize> {
        (0..WALL_WRITER_CONNECTIONS).zip(0..pool.options().get_max_connections()).map(|(writer, _connection)| writer).collect()
    }
}
