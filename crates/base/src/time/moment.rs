//! The check of one time.

use crate::refusal::Refusal;

/// A stored or taken time: refused when it is before 1970.
///
/// # Errors
/// `TimeBeforeEpoch` when it is below zero.
pub const fn parse(micros: i64) -> Result<i64, Refusal> {
    if micros >= 0 { Ok(micros) } else { Err(Refusal::TimeBeforeEpoch) }
}
