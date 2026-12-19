//! Amount (founder-rulings.md#value, rule 2; checked arithmetic on amounts, ban 6 of docs/ban.md; founder-rulings.md#atoms-and-units, 2026-11-12,
//! "agreed with the recommendation."): a quantity in whole minor units of one measure, a count that can be negated and added
//! with no wrap, so the lowest i64 is not one (`base::amount::parse_minor`). An amount is one plain value, so it is defined once as these functions and
//! held as a plain private `i64` of the row that states it, never in a single-field type (ban 17). Arithmetic on amounts is
//! these checked functions only.

use crate::refusal::Refusal;
use crate::value::Sign;
use std::cmp::Ordering;

/// Zero, stated.
pub const ZERO: i64 = 0;

/// The amount `left` and `right` make added.
///
/// # Errors
/// `AmountOverflow` when the sum does not fit 64 bits; the abstract unit's `AmountOutOfRange` when it is the lowest i64.
pub fn checked_add(left: i64, right: i64) -> Result<i64, Refusal> {
    let sum = left.checked_add(right).ok_or(Refusal::AmountOverflow)?;
    base::amount::parse_minor(sum).map_err(Refusal::Unit)
}

/// The amount `left` makes less `right`.
///
/// # Errors
/// `AmountOverflow` when the difference does not fit 64 bits; the abstract unit's `AmountOutOfRange` when it is the lowest i64.
pub fn checked_sub(left: i64, right: i64) -> Result<i64, Refusal> {
    let difference = left.checked_sub(right).ok_or(Refusal::AmountOverflow)?;
    base::amount::parse_minor(difference).map_err(Refusal::Unit)
}

/// The amount a net of a transaction's paths comes to: a net past 64 bits, or one that lands on the lowest i64 (which fits 64
/// bits and is no amount), is `AmountOverflow`, the record unit's own code for a balance or a net out of range.
///
/// # Errors
/// `AmountOverflow` when the net does not fit 64 bits or is the lowest i64.
pub fn of_net(net: i128) -> Result<i64, Refusal> {
    match i64::try_from(net) {
        Ok(minor) if minor != i64::MIN => Ok(minor),
        Ok(_) | Err(_) => Err(Refusal::AmountOverflow),
    }
}

/// The side of zero `amount` is on.
#[must_use]
pub fn sign(amount: i64) -> Sign {
    match amount.cmp(&ZERO) {
        Ordering::Less => Sign::Negative,
        Ordering::Equal => Sign::Zero,
        Ordering::Greater => Sign::Positive,
    }
}
