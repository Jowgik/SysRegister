//! Waiting for the reading that covers an ask.

use super::reading::Reading;
use super::shared::Time;
use crate::refusal::Refusal;

impl Time {
    /// The database's time, read after `ticket` was asked for: the latest reading, which covers it, or the first to.
    ///
    /// # Errors
    /// The database's refusal of the reading; `WriterCrashed` when the reading task is gone; `TimeUnread` for a reading that
    /// covers the ask yet holds no time, which no task publishes.
    pub(in crate::writer) async fn reading(&self, ticket: u64) -> Result<i64, Refusal> {
        let mut seen = self.latest.clone();
        let reached = seen.wait_for(|reading| reading.covers(ticket)).await.map_err(|_ended| Refusal::WriterCrashed)?;
        match &*reached {
            Reading::Read { covers: _, time } => time.clone(),
            Reading::Unread => Err(Refusal::TimeUnread),
        }
    }
}
