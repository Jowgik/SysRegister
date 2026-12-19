//! The unit a context judges.

use base::fact::Fact;
use base::id::Uuid;
use std::collections::BTreeMap;

/// The unit a context judges: one, by its id and its facts keyed by attribute, or none, for an operation an act calls that touches
/// no unit, so no id stands in for a unit that is not there.
#[derive(Debug, Clone)]
pub enum Judged<'a> {
    /// The unit judged.
    Unit {
        /// Its id.
        id: Uuid,
        /// Its facts, keyed by attribute.
        facts: BTreeMap<Uuid, &'a Fact>,
    },
    /// No unit: an operand that reads the unit's id or a fact of it is refused with `UnitNotGiven`.
    NoUnit,
}
