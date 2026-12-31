//! Text a fact states (founder-rulings.md#atoms-and-units, 2026-11-12, "agreed with the recommendation."): at most `LIMIT` bytes.
//! The text is one plain value, so its one check is this function and a fact holds it as a plain private `String`, never
//! in a single-field type (ban 17). A fact's text is stored as bytes; outside text the store holds in a text column (a
//! custom key, a reason) passes `column`, the one home of what such a column holds.

use crate::limits::FACT_VALUE_BYTES;
use crate::refusal::Refusal;

/// The longest text a fact states, in bytes: 1 MiB.
pub const LIMIT: usize = FACT_VALUE_BYTES;

/// Outside text a fact states.
///
/// # Errors
/// `TextTooLong` when it is longer than `LIMIT` bytes.
pub fn parse(text: &str) -> Result<String, Refusal> {
    if text.len() > LIMIT { Err(Refusal::TextTooLong) } else { Ok(text.to_owned()) }
}

/// Outside text the store holds in a text column: a text column holds no NUL character (Postgres refuses one at the insert),
/// so such text is refused here, before the store, by its own code. Every atom that takes such text from outside admits it
/// through this one check.
///
/// # Errors
/// `TextHoldsNul` when the text holds a NUL character.
pub fn column(text: &str) -> Result<&str, Refusal> {
    if text.contains('\0') { Err(Refusal::TextHoldsNul) } else { Ok(text) }
}

/// A name the store holds in a text column: through `column`, then `parse`. The one home of a name's check: a kind's name, a
/// state's, a parameter's and an operation's.
///
/// # Errors
/// `TextHoldsNul` or `TextTooLong`.
pub fn named(text: &str) -> Result<String, Refusal> {
    parse(column(text)?)
}
