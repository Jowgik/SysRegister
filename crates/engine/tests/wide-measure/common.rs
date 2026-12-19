//! What the wide measure shares beside the fixture (founder-rulings.md#the-test): the world it measures in, a wall that is its own
//! project, whose agent kind states `AGENT_STATE` and describes the world's attribute. The database is the one `DATABASE_URL` names;
//! each run makes a database of its own on it.

pub(crate) use fixture::lane::{found, lane};
pub(crate) use fixture::outcome::{denied, ok, run, shown};
pub(crate) use fixture::world::World;

/// What the world of the measure holds beside the fixture's.
pub(crate) trait MeasureWorld: Sized {
    /// A world that is its own project, whose agent kind states `AGENT_STATE` and describes the world's attribute.
    fn new() -> Self;
}

impl MeasureWorld for World {
    fn new() -> Self {
        Self::describing()
    }
}
