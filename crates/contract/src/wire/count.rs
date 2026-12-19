//! Turns a size the engine holds into the whole number the wire shows.

use crate::refusal::Refusal;

/// A count or a place the engine holds as a size, as the whole number the wire shows: the one conversion.
///
/// # Errors
/// `CountBeyondRange` (the seal's, through the engine) for one that does not fit 63 bits.
pub fn counted(number: usize) -> Result<i64, Refusal> {
    i64::try_from(number).map_err(|_beyond| Refusal::from(engine::refusal::Refusal::from(seal::refusal::Refusal::CountBeyondRange)))
}
