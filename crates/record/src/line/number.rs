//! The number of one line.

use crate::refusal::Refusal;

/// The first line of a transaction.
pub const FIRST: i64 = 1;

/// A stored line number.
///
/// # Errors
/// `LineBelowOne` when it is below 1.
pub const fn parse(number: i64) -> Result<i64, Refusal> {
    if number >= FIRST { Ok(number) } else { Err(Refusal::LineBelowOne) }
}

/// The line after `line`.
///
/// # Errors
/// `LineOverflow` when `line` is the highest line a number can hold.
pub fn next(line: i64) -> Result<i64, Refusal> {
    line.checked_add(1).ok_or(Refusal::LineOverflow)
}

/// The line the count `next` holds, and the count moves on to the line after it: the one counter of every numbered row, the
/// record's facts and holdings (`Lines`) and the engine's declarations and their ends alike.
///
/// # Errors
/// `LineOverflow` when the line held is the highest a number can hold.
pub fn take(next: &mut i64) -> Result<i64, Refusal> {
    let line = *next;
    *next = self::next(line)?;
    Ok(line)
}
