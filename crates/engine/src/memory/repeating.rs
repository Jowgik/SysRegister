//! Finds the refusal an ask repeats.

use super::whole::Memory;
use crate::cause::Cause;
use action::operation::Called;
use base::id::Uuid;

impl Memory {
    /// The first refusal's transaction the agent's ask repeats: an act of the agent was refused calling `called`, by `cause`, with
    /// no applied act of the agent after it.
    #[must_use]
    pub fn repeating(&self, agent: Uuid, called: Called<Cause>, cause: Cause) -> Option<Uuid> {
        self.refusals.get(&agent)?.get(&(called, cause)).copied()
    }
}
