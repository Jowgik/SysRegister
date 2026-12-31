//! One refusal's attempts by its actor since the actor's last applied act.
//!
//! Decided 2026-11-14b, A and B: the first refusal is recorded in full by its transaction and every repeat after it is a recorded
//! attempt, one repeat row in the wall's `repeats` table, never a refusal act of its own. The history here is the one typed
//! view of those attempts: its count, its first and last times, the actor (the agent the acts were signed by, never copied onto
//! a row as new key metadata), and the transaction of the first refusal it keeps linked to.

use crate::refusal::Refusal;
use base::id::Uuid;

/// The attempts of one refusal by one actor, since that actor's last applied act, in the order they were recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusalHistory {
    actor: Uuid,
    first: Uuid,
    count: i64,
    first_time: i64,
    last_time: i64,
}

impl RefusalHistory {
    /// The first refusal of the history: the transaction `first` by `actor` at `time`, counted once.
    #[must_use]
    pub(crate) const fn from_first(actor: Uuid, first: Uuid, time: i64) -> Self {
        Self { actor, first, count: 1, first_time: time, last_time: time }
    }

    /// The history after the next attempt at `time`: the count rises by one, the first transaction and first time stay, and the
    /// last time is the latest attempt's.
    ///
    /// # Errors
    /// `AttemptsBeyondCount` when the count would pass the largest a count holds.
    pub(crate) fn next(&self, time: i64) -> Result<Self, Refusal> {
        let count = self.count.checked_add(1).ok_or(Refusal::AttemptsBeyondCount)?;
        Ok(Self { actor: self.actor, first: self.first, count, first_time: self.first_time, last_time: self.last_time.max(time) })
    }

    /// A history read back from its stored attempts: `count` attempts from `first_time` to `last_time`, the first recorded by
    /// `first`, made by `actor`.
    ///
    /// # Errors
    /// `AttemptsBeyondCount` when `count` is below one.
    pub(crate) fn loaded(actor: Uuid, first: Uuid, count: i64, first_time: i64, last_time: i64) -> Result<Self, Refusal> {
        if count < 1 {
            return Err(Refusal::AttemptsBeyondCount);
        }
        Ok(Self { actor, first, count, first_time, last_time })
    }

    /// The agent the attempts were signed by.
    #[must_use]
    pub const fn actor(&self) -> Uuid {
        self.actor
    }

    /// The first refusal's transaction, the one every attempt repeats.
    #[must_use]
    pub const fn first(&self) -> Uuid {
        self.first
    }

    /// How many attempts the history holds, the first refusal counted.
    #[must_use]
    pub const fn count(&self) -> i64 {
        self.count
    }

    /// The writer's time of the first refusal.
    #[must_use]
    pub const fn first_time(&self) -> i64 {
        self.first_time
    }

    /// The writer's time of the latest attempt.
    #[must_use]
    pub const fn last_time(&self) -> i64 {
        self.last_time
    }
}

#[cfg(test)]
mod tests {
    use super::RefusalHistory;
    use base::id;
    use support::failure::{Failure, same};

    /// A history counts each attempt, keeps the first transaction and first time, updates the last time, and keeps its actor.
    #[test]
    fn correct_refusal_history_counts_each_attempt_and_keeps_the_first_transaction() -> Result<(), Failure> {
        let (actor, first) = (id::issue(), id::issue());
        let once = RefusalHistory::from_first(actor, first, 10);
        same("the first refusal's actor", &once.actor(), &actor)?;
        same("the first refusal's transaction", &once.first(), &first)?;
        same("the first refusal's count", &once.count(), &1)?;
        same("the first refusal's times", &(once.first_time(), once.last_time()), &(10, 10))?;
        let again = once.next(25)?;
        same("the repeat's count", &again.count(), &2)?;
        same("the repeat keeps its first transaction", &again.first(), &first)?;
        same("the repeat keeps its first time and takes the later last time", &(again.first_time(), again.last_time()), &(10, 25))?;
        same("the repeat keeps its actor", &again.actor(), &actor)?;
        let earlier = again.next(20)?;
        same("an earlier clock does not move the last time back", &earlier.last_time(), &25)?;
        same("a loaded history holds its count and times", &RefusalHistory::loaded(actor, first, 4, 10, 25)?, &RefusalHistory { actor, first, count: 4, first_time: 10, last_time: 25 })?;
        same("a loaded history with no attempt is refused", &RefusalHistory::loaded(actor, first, 0, 10, 10), &Err(crate::refusal::Refusal::AttemptsBeyondCount))
    }
}
