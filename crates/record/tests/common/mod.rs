//! What every record test shares: a refusal asserted by its exact variant, and a good case read as a string refusal. Tests
//! use no assert macro (clippy.toml): each returns `Result<(), String>`.

use record::refusal::Refusal;
pub(crate) use support::row::want;

/// The call must not be refused: the good case that stands beside every refusal.
pub(crate) fn fine<T, E: Into<Refusal>>(what: &str, got: Result<T, E>) -> Result<T, String> {
    got.map_err(Into::into).map_err(|refusal: Refusal| format!("{what}: refused {refusal:?} ({})", refusal.code()))
}
