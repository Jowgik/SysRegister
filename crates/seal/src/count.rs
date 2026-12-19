//! Count (founder-rulings.md#hash-and-seal): how many leaves a commit wrote in one table, 1 or more. A table with none is absent from the
//! block; its count is never 0. A count is held as a plain `i64` field (founder-rulings.md#atoms-and-units: "a property that
//! is one plain value is defined once as its check and held as a plain private field, never in a single-field type"); this
//! module is the one check and the one set of conversions of it.

use crate::refusal::Refusal;

/// The least count a table a commit wrote in holds: one leaf.
pub const LEAST: i64 = 1;

/// A stored count, checked.
///
/// # Errors
/// `CountNotPositive` when it is below `LEAST`.
pub const fn parse(number: i64) -> Result<i64, Refusal> {
    if number >= LEAST { Ok(number) } else { Err(Refusal::CountNotPositive) }
}

/// The count of a list's length.
///
/// # Errors
/// `CountBeyondRange` when the length does not fit 63 bits; `CountNotPositive` for an empty list.
pub fn of_len(length: usize) -> Result<i64, Refusal> {
    let number = i64::try_from(length).map_err(|_beyond| Refusal::CountBeyondRange)?;
    parse(number)
}

/// The count as a length.
///
/// # Errors
/// `CountNotPositive` when it is below 1; `CountBeyondRange` when it does not fit this machine's length.
pub fn length(count: i64) -> Result<usize, Refusal> {
    usize::try_from(parse(count)?).map_err(|_beyond| Refusal::CountBeyondRange)
}

/// The index of the last leaf of a tree of `count` leaves: the count less one.
///
/// # Errors
/// As `length`.
pub fn last_index(count: i64) -> Result<usize, Refusal> {
    length(count)?.checked_sub(1).ok_or(Refusal::CountNotPositive)
}
