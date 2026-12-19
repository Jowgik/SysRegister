//! Holds a state to what its reader may read.

use super::state::State;
use crate::grant::ReadScope;
use base::id::Uuid;

impl State {
    /// The same state with only the facts the read grant `scope` lets its reader read of `unit` (`ReadScope::reads`).
    #[must_use]
    pub fn within(mut self, scope: &ReadScope, unit: Uuid) -> Self {
        self.facts.retain(|attribute, _value| scope.reads(*attribute, unit));
        self
    }
}
