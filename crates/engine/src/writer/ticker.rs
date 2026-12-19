//! A clock as a writer holds it.

use super::clock::Clock;
use super::time::Time;
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use sqlx::postgres::PgPool;
use std::collections::VecDeque;

/// A clock as a writer holds it.
#[derive(Debug, Clone)]
pub enum Ticker {
    /// The database's clock, read ahead of the batches (`Time`).
    System(Time),
    /// The times left to give.
    Replay(VecDeque<i64>),
}

impl Ticker {
    /// The clock as a writer holds it: on the database's clock, its reading task started on `pool`.
    ///
    /// # Errors
    /// `ReplayOfUnproven` when a replayed outcome is of a trigger that was not proven: it holds no time.
    pub(super) fn of(clock: Clock, pool: &PgPool) -> Result<Self, Refusal> {
        match clock {
            Clock::System => Ok(Self::System(Time::start(pool.clone()))),
            #[cfg(feature = "hand-clock")]
            Clock::Hand => Ok(Self::System(Time::start(pool.clone()))),
            Clock::Replay(outcomes) => Ok(Self::Replay(outcomes.iter().map(Outcome::time).collect::<Result<_, _>>()?)),
        }
    }
}
