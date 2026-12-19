//! Holds a unit that stands in a state the version moved to does not name.

use base::id::Uuid;

/// A unit that stands in a state the version moved to does not name: the unit, the attribute it states its state by and the state.
#[derive(Debug)]
pub struct Unnamed {
    pub(super) unit: Uuid,
    pub(super) attribute: Uuid,
    pub(super) state: String,
}
