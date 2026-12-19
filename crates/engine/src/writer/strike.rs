//! Writes the counts of unproven attempts no batch wrote.

use super::applying::Applying;
use super::timer::Timer;
use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use tokio::time::Instant;

impl Applying {
    /// The timer's minute: the counts of unproven attempts no batch wrote are written in a database transaction of their own,
    /// and the next minute begins (Decided 2026-11-15c). The counts are emptied only once the write commits.
    pub(super) async fn strike(&mut self) -> Result<(), Refusal> {
        match self.timer {
            Timer::Minute(_began) => self.timer = Timer::Minute(Instant::now()),
            #[cfg(feature = "hand-clock")]
            Timer::Hand => {}
        }
        if self.attempts.is_empty() {
            return Ok(());
        }
        let mut work = Work::begin(&self.pool, self.wall, &self.keys).await?;
        let kept = self.attempts.clone();
        let rows = self.attempts.taken();
        let written = match Prepared::batched(&rows) {
            Ok(inserts) => work.insert_all(inserts).await,
            Err(refused) => Err(refused),
        };
        let done = match written {
            Ok(()) => work.commit().await,
            Err(failure) => match work.rollback().await {
                Ok(()) => Err(failure),
                Err(unrolled) => Err(Refusal::undoing(failure, unrolled)),
            },
        };
        if done.is_err() {
            self.attempts = kept;
        }
        done
    }
}
