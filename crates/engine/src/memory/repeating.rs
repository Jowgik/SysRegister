//! Finds the refusal an ask repeats and advances its history.

use super::whole::Memory;
use crate::cause::Cause;
use crate::refusal::Refusal;
use crate::refusal_history::RefusalHistory;
use action::operation::Called;
use base::id::Uuid;

impl Memory {
    /// The first refusal's transaction the agent's ask repeats: an act of the agent was refused calling `called`, by `cause`, with
    /// no applied act of the agent after it.
    #[must_use]
    pub fn repeating(&self, agent: Uuid, called: Called<Cause>, cause: Cause) -> Option<Uuid> {
        self.refusals.history(agent, called, cause).map(RefusalHistory::first)
    }

    /// The history of the refusal the agent's ask repeats.
    #[must_use]
    pub fn refusal_history(&self, agent: Uuid, called: Called<Cause>, cause: Cause) -> Option<&RefusalHistory> {
        self.refusals.history(agent, called, cause)
    }

    /// Records the next attempt of the refusal `agent` repeats calling `called` by `cause`, at `time`: the repeat is a recorded
    /// attempt in this one owner, never a second refusal act. None when no such refusal stands.
    ///
    /// # Errors
    /// `AttemptsBeyondCount` when the history's count would pass the largest a count holds.
    pub fn repeated_attempt(&mut self, agent: Uuid, called: &Called<Cause>, cause: &Cause, time: i64) -> Result<Option<RefusalHistory>, Refusal> {
        self.refusals.repeated(agent, called, cause, time)
    }
}
