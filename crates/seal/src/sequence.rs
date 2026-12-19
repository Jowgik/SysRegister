//! Sequence (founder-rulings.md#hash-and-seal): a commit's number in its wall, from 1 with no gap. The
//! next is always the last plus one, checked; no caller chooses a number for a new block. A number is held as a plain `i64`
//! field (founder-rulings.md#atoms-and-units: "a property that is one plain value is defined once as its check and held as
//! a plain private field, never in a single-field type"); this module is the one check and the one step of it.

use crate::refusal::Refusal;

/// The first commit's number.
pub const FIRST: i64 = 1;

/// A stored number, checked.
///
/// # Errors
/// `SequenceNotPositive` when it is below 1.
pub const fn parse(number: i64) -> Result<i64, Refusal> {
    if number >= FIRST { Ok(number) } else { Err(Refusal::SequenceNotPositive) }
}

/// The number after `number`.
///
/// # Errors
/// `SequenceNotPositive` when `number` is below 1; `SequenceExhausted` when it is the highest number 63 bits hold.
pub fn following(number: i64) -> Result<i64, Refusal> {
    parse(number)?.checked_add(1).ok_or(Refusal::SequenceExhausted)
}

/// The number before `number`.
///
/// # Errors
/// `SequenceNotPositive` for the first number, which has none before it, and for a number below it.
pub fn preceding(number: i64) -> Result<i64, Refusal> {
    parse(number)?.checked_sub(1).ok_or(Refusal::SequenceNotPositive).and_then(parse)
}
