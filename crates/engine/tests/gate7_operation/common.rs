//! What every engine test shares: a fresh database made through the migrator, the origin's keys and a signed trigger, the
//! commands the tests send, the image of every table read back through the units' own types, and the checks of an outcome by
//! its exact variant. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>` (`support::failure`). The database is the one
//! `DATABASE_URL` names; each test makes a database of its own on it.

pub(crate) use fixture::image::{triggers};
pub(crate) use fixture::lane::{recorded, rows, trigger_of};
pub(crate) use fixture::outcome::{applied, denied, ok, refused, run};
pub(crate) use fixture::world::AGENT;
pub(crate) use fixture::image::{Image, image};
pub(crate) use fixture::world::World;
pub(crate) use fixture::lane::Lane;
pub(crate) use fixture::lane::lane;
pub(crate) use fixture::sealed::{Sealed};


