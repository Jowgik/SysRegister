//! Value (founder-rulings.md#value, rules 2, 4, 5): amounts in whole minor units with checked arithmetic, a holding per measure,
//! and rule 4's two sides. Each refusal is asserted by its exact variant beside a good case, so none passes for the wrong
//! reason.

mod common;

use base::refusal::Refusal as UnitRefusal;
use record::amount;
use base::id::Uuid;
use base::id as measure;
use common::{fine, want};
use record::line;
use record::refusal::Refusal;
use record::value::{Holding, Permit, Sides};
use support::failure::Failure;

fn amount(minor: i64) -> Result<i64, Failure> {
    fine("an amount", base::amount::parse_minor(minor))
}

fn sides(owe: Permit, hold: Permit) -> Sides {
    Sides::declare(owe, hold)
}

/// The holding a first path of `minor` opens, under `sides`.
fn opened(measure: Uuid, sides: &Sides, minor: i64) -> Result<Holding, Failure> {
    fine("an opened holding", Holding::open(sides, measure, amount(minor)?))
}

#[test]
fn correct_an_amount_outside_what_it_can_negate_is_refused() -> Result<(), Failure> {
    want("the lowest i64", base::amount::parse_minor(i64::MIN).map_err(Refusal::from), &Refusal::Unit(UnitRefusal::AmountOutOfRange))?;
    let lowest = amount(i64::MIN.checked_add(1).ok_or_else(|| Failure::overflow("the lowest i64 plus one"))?)?;
    let highest = amount(i64::MAX)?;
    if lowest.checked_neg() != Some(highest) {
        return Err(Failure::unequal("the lowest amount negated", &Some(highest), &lowest.checked_neg()));
    }
    Ok(())
}

#[test]
fn correct_amount_arithmetic_is_checked_and_overflow_is_refused() -> Result<(), Failure> {
    let sum = fine("2 plus 3", amount::checked_add(amount(2)?, amount(3)?))?;
    if sum != amount(5)? {
        return Err(Failure::unequal("2 plus 3", &5, &sum));
    }
    let difference = fine("5 minus 7", amount::checked_sub(amount(5)?, amount(7)?))?;
    if difference != amount(-2)? {
        return Err(Failure::unequal("5 minus 7", &-2, &difference));
    }
    want("highest plus one", amount::checked_add(amount(i64::MAX)?, amount(1)?), &Refusal::AmountOverflow)?;
    want("lowest minus one", amount::checked_add(amount(-i64::MAX)?, amount(-1)?), &Refusal::Unit(UnitRefusal::AmountOutOfRange))?;
    want("highest minus minus one", amount::checked_sub(amount(i64::MAX)?, amount(-1)?), &Refusal::AmountOverflow)?;
    want("lowest minus one by sub", amount::checked_sub(amount(-i64::MAX)?, amount(1)?), &Refusal::Unit(UnitRefusal::AmountOutOfRange))
}

#[test]
fn correct_a_holding_goes_below_zero_only_where_the_unit_may_owe() -> Result<(), Failure> {
    let measure = measure::issue();
    let owes = sides(Permit::Allowed, Permit::Refused);
    let does_not = sides(Permit::Refused, Permit::Allowed);
    let open = sides(Permit::Allowed, Permit::Allowed);
    let held = opened(measure, &open, 5)?;
    let held_by_one_who_may_not_owe = opened(measure, &does_not, 5)?;
    let good = fine("5 then minus 7 where it may owe", held.after(&owes, amount(-7)?))?;
    if good.balance() != amount(-2)? {
        return Err(Failure::unequal("the balance", &-2, &good.balance()));
    }
    want("5 then minus 7 where it may not owe", held_by_one_who_may_not_owe.after(&does_not, amount(-7)?), &Refusal::HoldingBelowZero)?;
    fine("5 then minus 5 where it may not owe", held_by_one_who_may_not_owe.after(&does_not, amount(-5)?)).map(|_zero| ())
}

#[test]
fn correct_a_holding_goes_above_zero_only_where_the_unit_may_hold() -> Result<(), Failure> {
    let measure = measure::issue();
    let holds = sides(Permit::Refused, Permit::Allowed);
    let does_not = sides(Permit::Allowed, Permit::Refused);
    let owing = opened(measure, &does_not, -5)?;
    let good = fine("-5 then 7 where it may hold", owing.after(&holds, amount(7)?))?;
    if good.balance() != amount(2)? {
        return Err(Failure::unequal("the balance", &2, &good.balance()));
    }
    want("-5 then 7 where it may not hold", owing.after(&does_not, amount(7)?), &Refusal::HoldingAboveZero)?;
    fine("-5 then 5 where it may not hold", owing.after(&does_not, amount(5)?)).map(|_zero| ())
}

#[test]
fn correct_an_opening_line_is_the_stated_balance_and_zero_is_allowed_where_the_unit_may_neither_owe_nor_hold() -> Result<(), Failure> {
    let measure = measure::issue();
    let neither = sides(Permit::Refused, Permit::Refused);
    let zero = opened(measure, &neither, 0)?;
    if zero.balance() != amount::ZERO {
        return Err(Failure::unequal("the opening balance", &amount::ZERO, &zero.balance()));
    }
    want("an opening line of 1", Holding::open(&neither, measure, amount(1)?), &Refusal::HoldingAboveZero)?;
    want("an opening line of -1", Holding::open(&neither, measure, amount(-1)?), &Refusal::HoldingBelowZero)
}

#[test]
fn correct_a_balance_that_overflows_is_refused_before_the_sides_are_asked() -> Result<(), Failure> {
    let measure = measure::issue();
    let both = sides(Permit::Allowed, Permit::Allowed);
    let top = opened(measure, &both, i64::MAX)?;
    want("one more", top.after(&both, amount(1)?), &Refusal::AmountOverflow)
}

#[test]
fn correct_each_measure_balances_on_its_own() -> Result<(), Failure> {
    let first = measure::issue();
    let second = measure::issue();
    let both = sides(Permit::Allowed, Permit::Allowed);
    let held = opened(first, &both, 5)?;
    let other = opened(second, &both, 3)?;
    let same = fine("a line on the first holding", held.after(&both, amount(5)?))?;
    if same.balance() != amount(10)? || same.measure() != first {
        return Err(Failure::unequal("the balance and measure of the holding the line is on", &(10, first), &(same.balance(), same.measure())));
    }
    if other.balance() != amount(3)? || other.measure() != second {
        return Err(Failure::unequal("the balance and measure of another measure's holding", &(3, second), &(other.balance(), other.measure())));
    }
    Ok(())
}

#[test]
fn correct_a_line_number_is_one_or_more_and_has_a_next_until_the_last() -> Result<(), Failure> {
    want("line 0", line::parse(0), &Refusal::LineBelowOne)?;
    want("line -1", line::parse(-1), &Refusal::LineBelowOne)?;
    let second = fine("the line after the first", line::next(line::FIRST))?;
    if second != 2 {
        return Err(Failure::unequal("the line after 1", &2, &second));
    }
    let last = fine("the highest line", line::parse(i64::MAX))?;
    want("the line after the highest", line::next(last), &Refusal::LineOverflow)
}

#[test]
fn correct_a_measure_is_the_name_it_was_stated_under_and_text_must_name_a_version_7_id() -> Result<(), Failure> {
    let issued = measure::issue();
    let parsed = fine("an issued name as text", measure::parse(&issued.to_string()))?;
    if parsed != issued {
        return Err(Failure::unequal("a measure parsed back", &issued, &parsed));
    }
    want(
        "a version 4 uuid",
        measure::parse("8b7a2a3e-6f3c-4b8e-9d3a-2f6a1b7c9e01"),
        &base::refusal::Refusal::IdNotVersion7,
    )
}
