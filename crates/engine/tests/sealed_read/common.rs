//! What every test of this folder shares: a fresh database made through the migrator, and the checks of an outcome by its exact
//! variant. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

pub(crate) use fixture::lane::{Lane, lane, rows};
pub(crate) use fixture::outcome::{applied, ok, run, said, shown};
pub(crate) use fixture::world::World;
pub(crate) use support::project::sealer_of;
