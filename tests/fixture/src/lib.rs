//! What every engine test shares (founder-rulings.md#the-test): the world of a wall, its founding act, the lane that founds it on a
//! fresh database, the image of every table read back through the units' own types, and the checks of an outcome by its exact
//! variant. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>` (`support::failure`). The database is the one `DATABASE_URL`
//! names; each test makes a database of its own on it.

pub mod carry;
pub mod held;
pub mod image;
pub mod keys;
pub mod lane;
pub mod listing;
pub mod mounted;
pub mod outcome;
pub mod sealed;
pub mod shared;
pub mod standing;
pub mod world;

pub use carry::ProjectWall;
pub use image::{Image, image, sorted, triggers};
pub use lane::{Counted, Founded, Lane, act_node, belongs, connect, count, found, found_in, fresh, fresh_with, grant_node, lane, lane_of, lane_under, not_granted, outside_count, recorded, rows, trigger_of, unsigned};
pub use outcome::{applied, denied, ok, refused, run};
pub use world::{AGENT, AGENT_STATE, AgentClass, AgentState, Automated, World};
