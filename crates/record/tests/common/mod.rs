//! What every record test shares: a refusal asserted by its exact variant, and a good case whose refusal is the test's failure. Tests
//! use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use record::refusal::Refusal;
use support::failure::Failure;
pub(crate) use support::row::want;

/// The call must not be refused: the good case that stands beside every refusal.
pub(crate) fn fine<T, E: Into<Refusal>>(what: &str, got: Result<T, E>) -> Result<T, Failure> {
    let read: Result<T, Refusal> = got.map_err(Into::into);
    support::row::good(what, read)
}
