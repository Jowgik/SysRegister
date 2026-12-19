//! The check that every unit a path names is known.

use crate::outcome::Cause;
use crate::refusal::Refusal;
use crate::transaction_unit::Transaction;
use base::id::Uuid;
use std::collections::BTreeSet;

impl<C: Cause, M> Transaction<C, M> {
    /// Connected (rule 2): every unit a path leaves or reaches is among the units the engine found.
    ///
    /// # Errors
    /// `PathUnitUnknown` when a path names a unit that is not in `known`.
    pub fn connected(&self, known: &[Uuid]) -> Result<(), Refusal> {
        let known: BTreeSet<Uuid> = known.iter().copied().collect();
        if self.paths.iter().all(|path| known.contains(&path.from()) && known.contains(&path.to())) { Ok(()) } else { Err(Refusal::PathUnitUnknown) }
    }
}
