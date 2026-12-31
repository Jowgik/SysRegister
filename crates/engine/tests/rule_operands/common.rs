//! What every engine test shares: a fresh database made through the migrator, the origin's keys and a signed trigger, the
//! commands the tests send, the image of every table read back through the units' own types, and the checks of an outcome by
//! its exact variant. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`. The database is the one
//! `DATABASE_URL` names; each test makes a database of its own on it.

use support::failure::Failure;
pub(crate) use fixture::image::{triggers};
pub(crate) use fixture::lane::{recorded, rows, trigger_of};
pub(crate) use fixture::outcome::{applied, denied, ok, refused, run};
pub(crate) use support::project::sealer_of;
pub(crate) use fixture::image::{Image, image};
pub(crate) use fixture::world::World;
pub(crate) use fixture::lane::Lane;
pub(crate) use fixture::lane::{lane, lane_of};


/// The speed floor of a write, founder-rulings.md 2026-11-09 (R15): 500 writes a second. `acts` acts, each one write, took `ms`
/// milliseconds; the error holds the measured rate.
pub(crate) fn writes_floor(acts: usize, ms: u128) -> Result<(), Failure> {
    const FLOOR_WRITES_A_SECOND: u128 = 500;
    let rate = u128::try_from(acts)?.checked_mul(1000).and_then(|scaled| scaled.checked_div(ms)).ok_or_else(|| Failure::overflow("the writes a second"))?;
    if rate < FLOOR_WRITES_A_SECOND { Err(Failure::unequal("the writes a second, at least the floor (founder-rulings.md, R15)", &FLOOR_WRITES_A_SECOND, &rate).within(&(acts, "acts in ms", ms))) } else { Ok(()) }
}
