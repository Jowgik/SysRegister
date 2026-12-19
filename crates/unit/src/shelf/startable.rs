//! The classes of kind a unit is started under.

use crate::records::Stateful;
use crate::shelf::body::Body;
use base::id::Uuid;
use record::value::Sides;

/// The classes of kind a unit is started under (founder, 2026-11-20: "no runtime. all must be typed."): the entity and the agent.
/// A kind of these classes gives the two sides a unit of it is started with, so the start takes them from the kind version and no
/// caller chooses them. Sealed by `Stateful`, whose seal only this crate's record-like kinds hold: no body outside this crate gives
/// sides, and the membership, operation, transaction and trigger bodies are not kinds a unit is started under.
pub trait Startable: Body + Stateful {
    /// The two sides a unit started under this kind declares.
    fn start_sides(&self) -> Sides;

    /// The attribute a unit started under this kind states its state by: the act ceilings count that fact with the start, not
    /// with the facts of the act (design.md section 6). The kind's state attribute, read from its facets.
    fn state_attribute(&self) -> Uuid {
        self.state()
    }
}
