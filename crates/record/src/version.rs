//! Version (founder-rulings.md#state; founder-rulings.md#atoms-and-units, 2026-11-12, "agreed with the recommendation."): a unit's version
//! number, 1 or more, counted by the engine and never chosen by a caller. A version number is one plain value, so it is
//! defined once as these functions and held as a plain private `i64` of the row it numbers, never in a single-field type
//! (ban 17).

use crate::refusal::Refusal;

/// The first version, the one a start writes.
pub const FIRST: i64 = 1;

/// A stored version number.
///
/// # Errors
/// `VersionBelowOne` when it is below 1.
pub const fn parse(number: i64) -> Result<i64, Refusal> {
    if number >= FIRST { Ok(number) } else { Err(Refusal::VersionBelowOne) }
}

/// The version after `version`.
///
/// # Errors
/// `VersionOverflow` when `version` is the highest version a number can hold.
pub fn next(version: i64) -> Result<i64, Refusal> {
    version.checked_add(1).ok_or(Refusal::VersionOverflow)
}

/// The version a kind's next declaration takes, given the version its holder has in force, read by the holder's keyed lookup:
/// the first for a kind with none in force, else the one after it. The one statement of the rule, for every holder of kinds.
///
/// # Errors
/// `VersionOverflow` when the version in force is the highest a number holds.
pub fn next_after(in_force: Option<i64>) -> Result<i64, Refusal> {
    match in_force {
        None => Ok(FIRST),
        Some(was) => next(was),
    }
}
