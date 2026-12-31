//! What the decimal fact checks share beside the fixture (founder-rulings.md#the-test): the world of these checks, whose agent kind
//! states `AGENT_STATE` apart from any attribute they declare, and a wall founded with every operation granted. Tests use no assert
//! macro (clippy.toml): each returns `Result<(), Failure>`. The database is the one `DATABASE_URL` names; each test makes a database
//! of its own on it.

pub(crate) use fixture::image::{Image, image, triggers};
pub(crate) use fixture::lane::{Founded, Lane, found, lane, lane_of, recorded, rows};
pub(crate) use fixture::outcome::{applied, denied, ok, refused, run};
pub(crate) use fixture::world::World;
pub(crate) use support::failure::Failure;
pub(crate) use support::project::sealer_of;

/// What the world of the decimal fact checks holds beside the fixture's.
pub(crate) trait DecimalWorld: Sized {
    /// A world whose agent kind states `AGENT_STATE`, apart from any attribute the checks declare.
    fn new() -> Self;
}

impl DecimalWorld for World {
    fn new() -> Self {
        Self::state_apart()
    }
}
