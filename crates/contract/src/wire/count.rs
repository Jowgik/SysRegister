//! Turns a size the engine holds into the whole number the wire shows, and adds two of them up.

use crate::refusal::Refusal;

/// The refusal of a count past what its number holds: `CountBeyondRange` (the seal's, through the engine).
#[must_use]
pub fn beyond_range() -> Refusal {
    Refusal::from(engine::refusal::Refusal::from(seal::refusal::Refusal::CountBeyondRange))
}

/// `one` and `other` together: the one sum of two counts.
///
/// # Errors
/// `CountBeyondRange` (`beyond_range`) when the sum does not fit a size.
pub fn summed(one: usize, other: usize) -> Result<usize, Refusal> {
    one.checked_add(other).ok_or_else(beyond_range)
}

/// A count or a place the engine holds as a size, as the whole number the wire shows: the one conversion.
///
/// # Errors
/// `CountBeyondRange` (the seal's, through the engine) for one that does not fit 63 bits.
pub fn counted(number: usize) -> Result<i64, Refusal> {
    i64::try_from(number).map_err(|_beyond| beyond_range())
}
