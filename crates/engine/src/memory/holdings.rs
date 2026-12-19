//! What a unit holds in a measure.

use super::whole::Memory;
use base::id::Uuid;
use record::value::Holding;

impl Memory {
    /// What `unit` holds in `measure`, when it holds anything there.
    #[must_use]
    pub fn holding(&self, unit: Uuid, measure: Uuid) -> Option<&Holding> {
        self.holdings.get(&(unit, measure))
    }
}
