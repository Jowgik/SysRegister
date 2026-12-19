//! The database's time inside a transaction.

use super::clock::Clock;
use super::database_time;
use super::work::Work;
use crate::refusal::Refusal;

impl Work {
    /// The database's time, read inside this transaction: `CURRENT_TIMESTAMP`, the start of the transaction (PostgreSQL 17,
    /// 9.9.5), in microseconds since 1970-01-01 UTC. It is the time of every transaction this one commits (Decided
    /// 2026-11-13d, founder-rulings.md#the-test: "db time."). A `timestamptz` is sent as an `int8` of microseconds since
    /// 2000-01-01 UTC (PostgreSQL 17, `timestamp_send`), which sqlx decodes as an `i64`; the column's type is checked first.
    ///
    /// # Errors
    /// The database library's refusal; `StoredKindMismatch` when the column is not a `timestamptz`; `ClockBeyondRange` past
    /// an `i64` of microseconds; `TimeBeforeEpoch` before 1970.
    pub(crate) async fn now(&mut self) -> Result<i64, Refusal> {
        match self.clock {
            Clock::Read(read) => Ok(read),
            Clock::Unread => {
                let time = database_time(self.transaction.connection()).await?;
                self.clock = Clock::Read(time);
                Ok(time)
            }
        }
    }
}
