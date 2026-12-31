//! Reads the number a path names.

use crate::refusal::Refusal;

/// The whole number a path names, from `least`.
///
/// # Errors
/// `NumberNotWhole` for a text that is not a whole number, or one below `least`.
pub fn path_number(text: &str, least: i64) -> Result<i64, Refusal> {
    let number: i64 = text.parse().map_err(|_unwhole| Refusal::NumberNotWhole)?;
    if number < least { Err(Refusal::NumberNotWhole) } else { Ok(number) }
}
