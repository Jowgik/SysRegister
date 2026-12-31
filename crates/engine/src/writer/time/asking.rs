//! Asking for a reading.

use super::shared::Time;
use crate::refusal::Refusal;
use std::sync::atomic::Ordering;

impl Time {
    /// Ask for a reading: the one that covers the ask is read after this call. The ticket is the place of the ask in the order of
    /// asks: the reading that covers it is the first one sent after it was made.
    ///
    /// # Errors
    /// `WriterCrashed` when the reading task has ended, so no reading covers the ask, and when the count of asks is past range, as
    /// for the pipe's batch ids.
    pub(in crate::writer) fn ask(&self) -> Result<u64, Refusal> {
        if self.task.is_finished() {
            return Err(Refusal::WriterCrashed);
        }
        let place = self.asked.fetch_add(1, Ordering::SeqCst).checked_add(1).ok_or(Refusal::WriterCrashed)?;
        self.wake.notify_one();
        Ok(place)
    }
}

#[cfg(test)]
mod tests {
    use super::{Refusal, Time};
    use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
    use std::time::Duration;
    use support::failure::{Failure, same};

    /// An ask of a reading task that has ended is refused where it is made. No connection is made: the task ends before it reads.
    #[test]
    fn concurrent_an_ask_of_an_ended_reading_task_is_refused() -> Result<(), Failure> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        runtime.block_on(async {
            let time = Time::start(PgPoolOptions::new().max_connections(1).connect_lazy_with(PgConnectOptions::new()));
            time.task.abort();
            let ended = async {
                while !time.task.is_finished() {
                    tokio::task::yield_now().await;
                }
            };
            tokio::time::timeout(Duration::from_secs(5), ended).await.map_err(|elapsed| Failure::unequal("the reading task", &"ended within five seconds", &elapsed))?;
            same("an ask of an ended reading task", &time.ask(), &Err(Refusal::WriterCrashed))
        })
    }
}
