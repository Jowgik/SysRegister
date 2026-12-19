//! The check of a transaction's reason.

use crate::refusal::Refusal;
use base::blank;

/// A transaction's reason (founder-rulings.md#transaction, "yes. needs reason"; core-rules.md row 10, "the reason is on the
/// transaction"), checked once, here, for a command where it is built (Decided 2026-11-13e, 3) and for a transaction where it
/// is made or read back: a person's own words or the rule an automation followed, never empty and never text no reader
/// can see (`base::blank`), holding no NUL byte, which no text column holds (`base::text::column`), and no longer than a
/// text the store holds (`base::text::LIMIT`).
///
/// # Errors
/// `ReasonBlank`; the abstract unit's refusal of a text a column does not hold (`TextHoldsNul`, `TextTooLong`), under its own code.
pub fn stated_reason(text: &str) -> Result<String, Refusal> {
    if blank::is_blank(text) {
        return Err(Refusal::ReasonBlank);
    }
    // The one check of text a text column holds (`base::text::column`): each of its refusals keeps its own code.
    Ok(base::text::parse(base::text::column(text)?)?)
}
