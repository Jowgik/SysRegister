//! What the operations tests share beside the fixture (founder-rulings.md#the-test): the world of these tests, a wall that is its own
//! project, whose agent kind states `AGENT_STATE` and describes the world's attribute. Tests use no assert macro (clippy.toml): each
//! returns `Result<(), String>`. The database is the one `DATABASE_URL` names; each test makes a database of its own on it.

pub(crate) use fixture::lane::{Founded, Lane, act_node, grant_node, lane, not_granted};
pub(crate) use fixture::outcome::{applied, denied, ok, run, shown};
pub(crate) use fixture::world::{AGENT, World};
pub(crate) use support::project::sealer_of;

/// What the world of these tests holds beside the fixture's.
pub(crate) trait OperationsWorld: Sized {
    /// A world that is its own project, whose agent kind states `AGENT_STATE` and describes the world's attribute.
    fn new() -> Self;
}

impl OperationsWorld for World {
    fn new() -> Self {
        Self::describing().projected()
    }
}
