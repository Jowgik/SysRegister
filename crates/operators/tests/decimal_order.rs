//! The order of a decimal in the operators (docs/research/decimal-facts.md, "Left out" item 1): equal, the four order operators and
//! between take two decimals at any two scales and compare their values exactly, with no float (`Decimal::compare`); a rule over a
//! decimal fact is judged by them. Each check is named by its bar and asserts the refusal by its variant and its code. No assert
//! macro (clippy.toml): each returns `Result<(), Failure>`.

use base::decimal::Decimal;
use fixture::shared::fact_of;
use base::fact::{Fact, FactType, FactValue};
use base::id::{self, Uuid};
use operators::compare::{Equatable, Ordered};
use operators::outcome::Outcome;
use operators::refusal::Refusal;
use operators::rule::{Context, Filter, Fold, Holder, Member, Operand, Operator, Rule};
use operators::value::Value;
use support::failure::Failure;

#[track_caller]
fn holds(what: &str, got: Outcome) -> Result<(), Failure> {
    match got {
        Outcome::Holds => Ok(()),
        Outcome::Refused(refusal) => Err(Failure::from(refusal).within(what)),
    }
}

#[track_caller]
fn refused(what: &str, got: Outcome, refusal: &Refusal, code: &str) -> Result<(), Failure> {
    match got {
        Outcome::Refused(found) if found == *refusal && found.code() == code => Ok(()),
        other @ (Outcome::Holds | Outcome::Refused(_)) => Err(Failure::unrefused(refusal, &other).within(&(what, code))),
    }
}

#[track_caller]
fn errs<T: std::fmt::Debug>(what: &str, got: Result<T, Refusal>, refusal: &Refusal, code: &str) -> Result<(), Failure> {
    match got {
        Err(found) if found == *refusal && found.code() == code => Ok(()),
        other => Err(Failure::unrefused(refusal, &other).within(&(what, code))),
    }
}

fn at(units: i64, scale: i64) -> Result<Decimal, base::refusal::Refusal> {
    Decimal::parse(units, scale)
}

fn stated(attribute: Uuid, units: i64, scale: i64) -> Result<Fact, Failure> {
    Ok(Fact::of(attribute, FactValue::decimal(units, scale)?))
}

fn constant(units: i64, scale: i64) -> Result<Operand, Failure> {
    Ok(Operand::Constant(FactValue::decimal(units, scale).map(Value::fact)?))
}

#[test]
fn correct_two_decimals_at_two_scales_compare_by_their_values_and_each_operator_refuses_with_its_code() -> Result<(), Failure> {
    let (one_and_half, one_point_fifty) = (at(15, 1)?, at(150, 2)?);
    holds("1.5 equals 1.50", Equatable::equal(&one_and_half, &one_point_fifty))?;
    refused("1.5 differs from 1.50", Equatable::not_equal(&one_and_half, &one_point_fifty), &Refusal::MustDiffer, "JG1301")?;
    let (rate, tenth) = (at(825, 4)?, at(1, 1)?);
    holds("0.0825 < 0.1", Ordered::less_than(&rate, &tenth))?;
    refused("0.1 < 0.0825", Ordered::less_than(&tenth, &rate), &Refusal::MustBeLess, "JG1302")?;
    holds("1.5 <= 1.50", Ordered::less_than_or_equal(&one_and_half, &one_point_fifty))?;
    refused("0.1 <= 0.0825", Ordered::less_than_or_equal(&tenth, &rate), &Refusal::MustBeLessOrEqual, "JG1303")?;
    holds("0.1 > 0.0825", Ordered::greater_than(&tenth, &rate))?;
    refused("1.50 > 1.5", Ordered::greater_than(&one_point_fifty, &one_and_half), &Refusal::MustBeGreater, "JG1304")?;
    holds("1.50 >= 1.5", Ordered::greater_than_or_equal(&one_point_fifty, &one_and_half))?;
    refused("0.0825 >= 0.1", Ordered::greater_than_or_equal(&rate, &tenth), &Refusal::MustBeGreaterOrEqual, "JG1305")?;
    let (minus_one_and_half, minus_one_forty_five) = (at(-15, 1)?, at(-145, 2)?);
    holds("-1.5 < -1.45", Ordered::less_than(&minus_one_and_half, &minus_one_forty_five))?;
    holds("0.0825 within 0 and 0.1", Ordered::between(&rate, &at(0, 0)?, &tenth))?;
    holds("0.1 within 0.0825 and 0.10", Ordered::between(&tenth, &rate, &at(10, 2)?))?;
    refused("0.1 within 0 and 0.0825", Ordered::between(&tenth, &at(0, 0)?, &rate), &Refusal::MustBeBetween, "JG1306")?;
    refused("bounds 0.1 to 0.0825", Ordered::between(&rate, &tenth, &rate), &Refusal::BoundsNotAscending, "JG1321")
}

#[test]
fn correct_the_widest_decimals_compare_exactly_with_no_overflow() -> Result<(), Failure> {
    let (most_whole, most_fine) = (at(i64::MAX, 0)?, at(i64::MAX, 18)?);
    holds("9223372036854775807 > 9.223372036854775807", Ordered::greater_than(&most_whole, &most_fine))?;
    let (least_whole, least_fine) = (at(-i64::MAX, 0)?, at(-i64::MAX, 18)?);
    holds("-9223372036854775807 < -9.223372036854775807", Ordered::less_than(&least_whole, &least_fine))?;
    holds("1 equals 1.000000000000000000", Equatable::equal(&at(1, 0)?, &at(1_000_000_000_000_000_000, 18)?))?;
    refused("1 equals 1.000000000000000001", Equatable::equal(&at(1, 0)?, &at(1_000_000_000_000_000_001, 18)?), &Refusal::MustBeEqual, "JG1300")?;
    holds("0.000000000000000001 > 0", Ordered::greater_than(&at(1, 18)?, &at(0, 0)?))?;
    holds("-0.000000000000000001 < 0", Ordered::less_than(&at(-1, 18)?, &at(0, 3)?))
}

#[test]
fn correct_a_rule_over_decimal_facts_is_judged_by_their_values_and_refused_with_the_operators_code() -> Result<(), Failure> {
    let (asking, agreed) = (id::issue(), id::issue());
    let within = Rule::declared(fact_of(agreed), Operator::LessThanOrEqual, fact_of(asking))?;
    let positive = Rule::declared(fact_of(agreed), Operator::GreaterThan, constant(0, 0)?)?;
    let bounds = Operand::Bounds { low: FactValue::decimal(1_300, 0).map(Value::fact)?, high: FactValue::decimal(1_500, 0).map(Value::fact)? };
    let banded = Rule::declared(fact_of(agreed), Operator::Between, bounds)?;
    let unit = id::issue();
    let good = [stated(asking, 145_012_345_678, 8)?, stated(agreed, 14_501_234, 4)?];
    let context = Context::of(unit, &good, &Member::Absent, 1_000)?;
    holds("1450.1234 <= 1450.12345678", within.check(&context)?)?;
    holds("1450.1234 > 0", positive.check(&context)?)?;
    holds("1450.1234 within 1300 and 1500", banded.check(&context)?)?;
    let bad = [stated(asking, 145_012_345_678, 8)?, stated(agreed, 14_501_235, 4)?];
    let context = Context::of(unit, &bad, &Member::Absent, 1_000)?;
    refused("1450.1235 <= 1450.12345678", within.check(&context)?, &Refusal::MustBeLessOrEqual, "JG1303")?;
    let low = [stated(asking, 1, 0)?, stated(agreed, -1, 18)?];
    let context = Context::of(unit, &low, &Member::Absent, 1_000)?;
    refused("-0.000000000000000001 > 0", positive.check(&context)?, &Refusal::MustBeGreater, "JG1304")?;
    refused("-0.000000000000000001 within 1300 and 1500", banded.check(&context)?, &Refusal::MustBeBetween, "JG1306")?;
    errs(
        "bounds 1500 to 1300",
        Rule::declared(fact_of(agreed), Operator::Between, Operand::Bounds { low: FactValue::decimal(1_500, 0).map(Value::fact)?, high: FactValue::decimal(13_000, 1).map(Value::fact)? }),
        &Refusal::BoundsNotAscending,
        "JG1321",
    )
}

#[test]
fn correct_a_decimal_takes_no_operator_it_has_no_meaning_for_and_meets_no_other_type() -> Result<(), Failure> {
    let (rate, flag) = (id::issue(), id::issue());
    errs("a decimal implies", Rule::declared(fact_of(rate), Operator::Implies, fact_of(rate)), &Refusal::OperatorNotForType, "JG1322")?;
    errs("a decimal overlaps", Rule::declared(fact_of(rate), Operator::Overlaps, fact_of(rate)), &Refusal::OperatorNotForType, "JG1322")?;
    errs("a decimal against a number", Rule::declared(fact_of(rate), Operator::Equal, Operand::Constant(Value::fact(FactValue::number(1)))), &Refusal::OperandTypesDiffer, "JG1323")?;
    errs(
        "a decimal against a yes or no",
        Rule::declared(fact_of(rate), Operator::LessThan, Operand::Fact { holder: Holder::Unit, attribute: flag, fact_type: FactType::YesNo }),
        &Refusal::OperandTypesDiffer,
        "JG1323",
    )?;
    for function in [Fold::Sum, Fold::Minimum, Fold::Maximum, Fold::Distinct] {
        let folded = Operand::Fold { function: function.clone(), attribute: rate, fact_type: FactType::Decimal, filter: Filter::all() };
        errs(&format!("a {function:?} of decimals"), Rule::declared(folded, Operator::Equal, constant(1, 0)?), &Refusal::FoldNotForType, "JG1331")?;
    }
    errs("a decimal of scale 19", FactValue::decimal(1, 19).map(Value::fact).map_err(Refusal::Unit), &Refusal::Unit(base::refusal::Refusal::DecimalScaleTooLarge), "JG326")?;
    errs("a decimal of the lowest i64", FactValue::decimal(i64::MIN, 0).map(Value::fact).map_err(Refusal::Unit), &Refusal::Unit(base::refusal::Refusal::DecimalOutOfRange), "JG327")
}

#[test]
fn correct_a_decimal_rule_reads_a_fact_of_another_type_or_none_as_an_error_never_a_pass() -> Result<(), Failure> {
    let rate = id::issue();
    let rule = Rule::declared(fact_of(rate), Operator::GreaterThan, constant(0, 0)?)?;
    let unit = id::issue();
    let number = [Fact::of(rate, FactValue::number(5))];
    errs("a number where the rule reads a decimal", rule.check(&Context::of(unit, &number, &Member::Absent, 1_000)?), &Refusal::FactTypeWrong, "JG1326")?;
    let none: [Fact; 0] = [];
    errs("no fact where the rule reads a decimal", rule.check(&Context::of(unit, &none, &Member::Absent, 1_000)?), &Refusal::FactMissing, "JG1325")
}

#[test]
fn deterministic_a_decimal_rule_judges_the_same_operands_the_same_every_time_and_by_value_not_by_scale() -> Result<(), Failure> {
    let (left, right) = (id::issue(), id::issue());
    let rule = Rule::declared(fact_of(left), Operator::Equal, fact_of(right))?;
    let unit = id::issue();
    let facts = [stated(left, 15, 1)?, stated(right, 150_000, 5)?];
    let context = Context::of(unit, &facts, &Member::Absent, 1_000)?;
    let mut outcomes = Vec::new();
    for _each in 0_i32..100_i32 {
        outcomes.push(rule.check(&context)?);
    }
    if outcomes.iter().all(|outcome| *outcome == Outcome::Holds) { Ok(()) } else { Err(Failure::unequal("every outcome of 1.5 against 1.50000", &Outcome::Holds, &outcomes)) }
}
