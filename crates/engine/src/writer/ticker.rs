//! A clock as a writer holds it.

use super::clock::Clock;
use super::recording::Replayed;
use super::time::Time;
use crate::refusal::Refusal;
use sqlx::postgres::PgPool;
use std::collections::VecDeque;

/// A clock as a writer holds it.
#[derive(Debug, Clone)]
pub enum Ticker {
    /// The database's clock, read ahead of the batches (`Time`).
    System(Time),
    /// The acts left to replay, each with the time to give and how its refusal was recorded.
    Replay(VecDeque<Replayed>),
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
            Clock::Replay(outcomes) => Ok(Self::Replay(outcomes.iter().map(Replayed::of).collect::<Result<_, _>>()?)),
        }
    }
}
