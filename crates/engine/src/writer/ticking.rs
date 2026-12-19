//! Gives the writer its next time.

use super::ticker::Ticker;
use crate::refusal::Refusal;
use crate::store::database_time;
use base::time::{Last, Stamp};

impl Ticker {
    /// The time a batch begins at: the database's time on `link`, or the first time a replay holds, which it does not give
    /// away: a replayed wall begins at the first act it replays.
    pub(super) async fn beginning(&self, link: &mut sqlx::pool::PoolConnection<sqlx::Postgres>) -> Result<i64, Refusal> {
        match self {
            Self::System(_time) => database_time(link).await,
            Self::Replay(times) => times.front().copied().ok_or(Refusal::ReplayExhausted),
        }
    }

    /// The next time: the `reading` of the batch, the database's time read once for every act of it, or the next replayed
    /// time, admitted by the one rule of `Last` (never before the last one).
    pub(super) fn next(&mut self, reading: i64, last: Last) -> Result<Stamp, Refusal> {
        let reading = match self {
            Self::System(_time) => reading,
            Self::Replay(times) => times.pop_front().ok_or(Refusal::ReplayExhausted)?,
        };
        Ok(last.admit(reading)?)
    }
}
