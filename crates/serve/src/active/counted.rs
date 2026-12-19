//! One count of a product's monthly active users.

use base::id::Uuid;
use contract::refusal::Refusal;
use engine::refusal::Refusal as EngineRefusal;
use std::collections::BTreeSet;

/// One count of a product's monthly active users and what its read cost: the live walls read, the rows they gave and the time it took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Active {
    pub(super) agents: BTreeSet<Uuid>,
    pub(super) walls: usize,
    pub(super) rows: usize,
}

impl Active {
    /// The number of distinct agents counted.
    ///
    /// # Errors
    /// `ValueOutOfRange` when the count does not fit a `u64`.
    pub fn count(&self) -> Result<u64, Refusal> {
        u64::try_from(self.agents.len()).map_err(|_beyond| Refusal::from(EngineRefusal::ValueOutOfRange))
    }
}
