//! The last fact of each attribute.

use super::whole::Memory;
use base::id::Uuid;
use base::mark::Read;
use record::fact::FactRow;

impl Memory {
    /// What `unit` last states of `attribute`, when it ever stated it.
    #[must_use]
    pub fn last_fact(&self, unit: Uuid, attribute: Uuid) -> Option<&FactRow<Read>> {
        self.facts.get(&(unit, attribute))
    }
}
