//! Bytes a fact states (founder-rulings.md#atoms-and-units, 2026-11-12, "agreed with the recommendation."): at most `LIMIT` bytes.
//! The bytes are one plain value, so their one check is this function and a fact holds them as a plain private `Vec<u8>`,
//! never in a single-field type (ban 17).

use crate::limits::FACT_VALUE_BYTES;
use crate::refusal::Refusal;

/// The most bytes a fact states: 1 MiB.
pub const LIMIT: usize = FACT_VALUE_BYTES;

/// Outside bytes a fact states.
///
/// # Errors
/// `BlobTooLong` when they are longer than `LIMIT` bytes.
pub fn parse(bytes: &[u8]) -> Result<Vec<u8>, Refusal> {
    if bytes.len() > LIMIT { Err(Refusal::BlobTooLong) } else { Ok(bytes.to_vec()) }
}
