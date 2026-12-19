//! An amount's minor units (founder-rulings.md#value, rule 2; founder-rulings.md#atoms-and-units, 2026-11-12, "agreed with the
//! recommendation."): a quantity in whole minor units, a count that can be negated, so the lowest i64 is not one. The one check
//! of minor units read from outside or from a row, here because a fact's value holds an amount and every atom holds facts; the
//! arithmetic on amounts is the record unit's (`record::amount`).

use crate::refusal::Refusal;

/// The least amount: the negation of the most, so every amount has a negation and the lowest i64 is no amount.
pub const LEAST: i64 = -9_223_372_036_854_775_807;

/// Outside or stored minor units naming an amount.
///
/// # Errors
/// `AmountOutOfRange` for the lowest i64.
pub const fn parse_minor(minor: i64) -> Result<i64, Refusal> {
    if minor < LEAST { Err(Refusal::AmountOutOfRange) } else { Ok(minor) }
}
