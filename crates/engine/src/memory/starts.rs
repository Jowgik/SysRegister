//! The starts of the wall's units.

use super::whole::Memory;
use base::id::Uuid;
use base::mark::Read;
use record::start::Start;

impl Memory {
    /// The starts of the wall among `named`, in the order named.
    #[must_use]
    pub fn starts_among(&self, named: &[Uuid]) -> Vec<Start<Read>> {
        named.iter().filter_map(|unit| self.starts.get(unit).cloned()).collect()
    }
}
