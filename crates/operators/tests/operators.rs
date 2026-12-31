//! The generic comparison operators, each beside its refusal, for every type it applies to. A check asserts which refusal
//! came back, by its variant and its code, so a refusal cannot pass for the wrong reason (core-rules.md, bar 5).

use base::fact::{Fact, FactType, FactValue};
use base::id::{self, Uuid};
use operators::compare::{Equatable, Ordered};
use operators::outcome::Outcome;
use operators::refusal::Refusal;
use operators::rule::{Context, Holder, Member, NodeMember, Operand, Operator, Rule, SpanType};
use operators::span::{AmountSpan, Ranged, TimeSpan};
use operators::value::Value;
use std::collections::BTreeSet;
use std::io::Write as _;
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
fn judged(what: &str, got: Result<Outcome, Refusal>) -> Result<Outcome, Failure> {
    match got {
        Ok(outcome) => Ok(outcome),
        Err(refusal) => Err(Failure::from(refusal).within(what)),
    }
}

#[track_caller]
fn errs<T: std::fmt::Debug>(what: &str, got: Result<T, Refusal>, refusal: &Refusal, code: &str) -> Result<(), Failure> {
    match got {
        Err(found) if found == *refusal && found.code() == code => Ok(()),
        other => Err(Failure::unrefused(refusal, &other).within(&(what, code))),
    }
}

fn equality<T: Equatable + ?Sized>(label: &str, one: &T, other: &T) -> Result<(), Failure> {
    holds(&format!("{label}: equal to itself"), Equatable::equal(one, one))?;
    refused(&format!("{label}: equal to another"), Equatable::equal(one, other), &Refusal::MustBeEqual, "JG1300")?;
    holds(&format!("{label}: differs from another"), Equatable::not_equal(one, other))?;
    refused(&format!("{label}: differs from itself"), Equatable::not_equal(one, one), &Refusal::MustDiffer, "JG1301")
}

/// `low` is below `high`, in the order of the type.
fn order<T: Ordered + ?Sized>(label: &str, low: &T, high: &T) -> Result<(), Failure> {
    holds(&format!("{label}: low < high"), Ordered::less_than(low, high))?;
    refused(&format!("{label}: high < low"), Ordered::less_than(high, low), &Refusal::MustBeLess, "JG1302")?;
    refused(&format!("{label}: low < low"), Ordered::less_than(low, low), &Refusal::MustBeLess, "JG1302")?;
    holds(&format!("{label}: low <= high"), Ordered::less_than_or_equal(low, high))?;
    holds(&format!("{label}: low <= low"), Ordered::less_than_or_equal(low, low))?;
    refused(&format!("{label}: high <= low"), Ordered::less_than_or_equal(high, low), &Refusal::MustBeLessOrEqual, "JG1303")?;
    holds(&format!("{label}: high > low"), Ordered::greater_than(high, low))?;
    refused(&format!("{label}: low > high"), Ordered::greater_than(low, high), &Refusal::MustBeGreater, "JG1304")?;
    refused(&format!("{label}: low > low"), Ordered::greater_than(low, low), &Refusal::MustBeGreater, "JG1304")?;
    holds(&format!("{label}: high >= low"), Ordered::greater_than_or_equal(high, low))?;
    holds(&format!("{label}: low >= low"), Ordered::greater_than_or_equal(low, low))?;
    refused(&format!("{label}: low >= high"), Ordered::greater_than_or_equal(low, high), &Refusal::MustBeGreaterOrEqual, "JG1305")
}

/// `below < low < inside < high < above`.
fn within<T: Ordered + ?Sized>(label: &str, below: &T, low: &T, inside: &T, high: &T, above: &T) -> Result<(), Failure> {
    holds(&format!("{label}: inside"), Ordered::between(inside, low, high))?;
    holds(&format!("{label}: at the low bound"), Ordered::between(low, low, high))?;
    holds(&format!("{label}: at the high bound"), Ordered::between(high, low, high))?;
    refused(&format!("{label}: below"), Ordered::between(below, low, high), &Refusal::MustBeBetween, "JG1306")?;
    refused(&format!("{label}: above"), Ordered::between(above, low, high), &Refusal::MustBeBetween, "JG1306")?;
    refused(&format!("{label}: bounds backwards"), Ordered::between(inside, high, low), &Refusal::BoundsNotAscending, "JG1321")
}

fn id_at(micros: i64) -> Result<Uuid, base::refusal::Refusal> {
    id::derive([7_u8; 32], micros)
}

#[test]
fn correct_equal_and_not_equal_on_every_type_jg1300_jg1301() -> Result<(), Failure> {
    equality("time or amount or number", &5_i64, &6_i64)?;
    equality("yes or no", &true, &false)?;
    equality("text", "open", "closed")?;
    equality::<[u8]>("bytes", &[1_u8, 2][..], &[1_u8, 3][..])?;
    equality("id", &id_at(1_000)?, &id_at(2_000)?)?;
    equality("span of time", &TimeSpan::new(1, 2)?, &TimeSpan::new(1, 3)?)?;
    equality("span of amounts", &AmountSpan::new(-1, 2)?, &AmountSpan::new(-1, 3)?)
}

#[test]
fn correct_the_four_order_operators_on_every_ordered_type_jg1302_to_jg1305() -> Result<(), Failure> {
    order("integer", &-5_i64, &5_i64)?;
    order("text", "apple", "banana")?;
    order("text by bytes, not by locale", "Z", "a")?;
    order::<[u8]>("bytes", &[1_u8, 2][..], &[1_u8, 2, 0][..])?;
    order("id", &id_at(1_000)?, &id_at(2_000)?)
}

#[test]
fn correct_between_includes_both_bounds_on_every_ordered_type_jg1306_jg1321() -> Result<(), Failure> {
    within("integer", &-1_i64, &0, &5, &10, &11)?;
    within("text", "a", "b", "c", "d", "e")?;
    within::<[u8]>("bytes", &[0_u8][..], &[1_u8][..], &[2_u8][..], &[3_u8][..], &[4_u8][..])?;
    within("id", &id_at(1_000)?, &id_at(2_000)?, &id_at(3_000)?, &id_at(4_000)?, &id_at(5_000)?)
}

/// Spans a = [10, 20), `overlapping` = [15, 25), `meeting` = [20, 30), `apart` = [30, 40), `inside` = [12, 18).
fn span_cases<R: Ranged>(label: &str, make: fn(i64, i64) -> Result<R, Refusal>) -> Result<(), Failure> {
    let [a, overlapping, meeting, apart, inside] =
        [make(10, 20), make(15, 25), make(20, 30), make(30, 40), make(12, 18)];
    let (a, overlapping, meeting, apart, inside) = (a?, overlapping?, meeting?, apart?, inside?);
    holds(&format!("{label}: overlapping spans overlap"), Ranged::overlaps(&a, &overlapping))?;
    holds(&format!("{label}: overlap is symmetric"), Ranged::overlaps(&overlapping, &a))?;
    holds(&format!("{label}: a span overlaps itself"), Ranged::overlaps(&a, &a))?;
    holds(&format!("{label}: a span inside overlaps"), Ranged::overlaps(&a, &inside))?;
    refused(&format!("{label}: spans that meet do not overlap"), Ranged::overlaps(&a, &meeting), &Refusal::MustOverlap, "JG1307")?;
    refused(&format!("{label}: spans apart do not overlap"), Ranged::overlaps(&a, &apart), &Refusal::MustOverlap, "JG1307")?;
    holds(&format!("{label}: spans that meet are disjoint"), Ranged::disjoint(&a, &meeting))?;
    holds(&format!("{label}: spans apart are disjoint"), Ranged::disjoint(&a, &apart))?;
    refused(&format!("{label}: overlapping spans are not disjoint"), Ranged::disjoint(&a, &overlapping), &Refusal::MustBeDisjoint, "JG1308")?;
    refused(&format!("{label}: a span is not disjoint from itself"), Ranged::disjoint(&a, &a), &Refusal::MustBeDisjoint, "JG1308")?;
    holds(&format!("{label}: contains the span inside"), Ranged::contains(&a, &inside))?;
    holds(&format!("{label}: contains itself"), Ranged::contains(&a, &a))?;
    refused(&format!("{label}: does not contain what overlaps"), Ranged::contains(&a, &overlapping), &Refusal::MustContain, "JG1309")?;
    refused(&format!("{label}: does not contain what holds it"), Ranged::contains(&inside, &a), &Refusal::MustContain, "JG1309")?;
    holds(&format!("{label}: contains its first point"), Ranged::contains_point(&a, 10))?;
    holds(&format!("{label}: contains its last point"), Ranged::contains_point(&a, 19))?;
    refused(&format!("{label}: not its end, which is half open"), Ranged::contains_point(&a, 20), &Refusal::MustContain, "JG1309")?;
    refused(&format!("{label}: not a point before it"), Ranged::contains_point(&a, 9), &Refusal::MustContain, "JG1309")?;
    holds(&format!("{label}: adjacent to what follows"), Ranged::adjacent(&a, &meeting))?;
    holds(&format!("{label}: adjacent to what precedes"), Ranged::adjacent(&meeting, &a))?;
    refused(&format!("{label}: not adjacent when apart"), Ranged::adjacent(&a, &apart), &Refusal::MustBeAdjacent, "JG1310")?;
    refused(&format!("{label}: not adjacent when overlapping"), Ranged::adjacent(&a, &overlapping), &Refusal::MustBeAdjacent, "JG1310")
}

#[test]
fn correct_overlaps_disjoint_contains_and_adjacent_on_spans_of_time_and_of_amounts_jg1307_to_jg1310() -> Result<(), Failure> {
    span_cases("time", TimeSpan::new)?;
    span_cases("amounts", AmountSpan::new)
}

#[test]
fn correct_a_span_is_never_empty_backwards_before_1970_or_at_the_lowest_amount_jg1320() -> Result<(), Failure> {
    errs("an empty span of time", TimeSpan::new(5, 5), &Refusal::SpanNotAscending, "JG1320")?;
    errs("a backwards span of time", TimeSpan::new(6, 5), &Refusal::SpanNotAscending, "JG1320")?;
    errs("an empty span of amounts", AmountSpan::new(5, 5), &Refusal::SpanNotAscending, "JG1320")?;
    errs("a backwards span of amounts", AmountSpan::new(6, 5), &Refusal::SpanNotAscending, "JG1320")?;
    errs("a span of time from before 1970", TimeSpan::new(-1, 5), &Refusal::Unit(base::refusal::Refusal::TimeBeforeEpoch), "JG205")?;
    errs("a span of amounts from the lowest i64", AmountSpan::new(i64::MIN, 5), &Refusal::Unit(base::refusal::Refusal::AmountOutOfRange), "JG300")?;
    let _first = TimeSpan::new(0, 1)?;
    let _second = AmountSpan::new(-5, 5)?;
    let _widest = AmountSpan::new(-9_223_372_036_854_775_807, i64::MAX)?;
    Ok(())
}

fn node_cases<R: Ranged>(label: &str, make: fn(i64, i64) -> Result<R, Refusal>) -> Result<(), Failure> {
    let spans = |pairs: &[(i64, i64)]| pairs.iter().map(|&(from, to)| make(from, to)).collect::<Result<Vec<R>, Refusal>>();
    holds(&format!("{label}: no members"), Ranged::no_two_overlap(&spans(&[])?))?;
    holds(&format!("{label}: one member"), Ranged::no_two_overlap(&spans(&[(1, 2)])?))?;
    holds(&format!("{label}: members that meet, out of order"), Ranged::no_two_overlap(&spans(&[(30, 40), (10, 20), (20, 30)])?))?;
    let overlap = |what: &str, pairs: &[(i64, i64)]| -> Result<(), Failure> {
        refused(&format!("{label}: {what}"), Ranged::no_two_overlap(&spans(pairs)?), &Refusal::MembersOverlap, "JG1311")
    };
    overlap("two overlapping members, out of order", &[(30, 40), (10, 25), (20, 30)])?;
    overlap("two equal members", &[(10, 20), (10, 20)])?;
    overlap("a member inside a long one that is not its neighbour in start order", &[(1, 100), (2, 3), (50, 60)])?;
    overlap("a member inside another", &[(10, 50), (20, 30)])
}

#[test]
fn correct_no_two_members_of_a_node_overlap_on_spans_of_time_and_of_amounts_jg1311() -> Result<(), Failure> {
    node_cases("time", TimeSpan::new)?;
    node_cases("amounts", AmountSpan::new)
}

fn attribute() -> Uuid {
    id::issue()
}

fn fact_operand(holder: Holder, fact_type: FactType) -> Operand {
    Operand::Fact { holder, attribute: attribute(), fact_type }
}

fn constant_time(at: i64) -> Result<Operand, Failure> {
    Ok(Operand::Constant(FactValue::time(at).map(Value::fact)?))
}

fn constant_amount(minor: i64) -> Result<Operand, Failure> {
    Ok(Operand::Constant(FactValue::amount(minor).map(Value::fact)?))
}

fn span_operand(span: SpanType) -> Operand {
    Operand::Span { holder: Holder::Unit, start: attribute(), end: attribute(), span }
}

fn accepted(what: &str, got: Result<Rule, Refusal>) -> Result<(), Failure> {
    match got {
        Ok(_made) => Ok(()),
        Err(refusal) => Err(Failure::from(refusal).within(what)),
    }
}

fn declared_ok(what: &str, left: Operand, operator: Operator, right: Operand) -> Result<(), Failure> {
    accepted(what, Rule::declared(left, operator, right))
}

fn declared_refused(what: &str, left: Operand, operator: Operator, right: Operand, refusal: &Refusal, code: &str) -> Result<(), Failure> {
    errs(what, Rule::declared(left, operator, right), refusal, code)
}

#[test]
fn correct_a_rule_is_declared_only_for_the_types_its_operator_applies_to() -> Result<(), Failure> {
    let times = SpanType::Time;
    let amounts = SpanType::Amount;
    for operator in [Operator::Equal, Operator::NotEqual] {
        declared_ok("equality of times", fact_operand(Holder::Unit, FactType::Time), operator.clone(), Operand::ActTime)?;
        declared_ok("equality of flags", fact_operand(Holder::Unit, FactType::YesNo), operator.clone(),fact_operand(Holder::Member, FactType::YesNo))?;
        declared_ok("equality of ids", Operand::Identity(Holder::Unit), operator.clone(), Operand::Identity(Holder::Member))?;
        declared_ok("equality of spans", span_operand(times.clone()), operator.clone(),span_operand(times.clone()))?;
        declared_ok("equality of bytes", fact_operand(Holder::Unit, FactType::Bytes), operator.clone(),fact_operand(Holder::Unit, FactType::Bytes))?;
    }
    for operator in [Operator::LessThan, Operator::LessThanOrEqual, Operator::GreaterThan, Operator::GreaterThanOrEqual] {
        declared_ok("order of times", fact_operand(Holder::Unit, FactType::Time), operator.clone(), Operand::ActTime)?;
        declared_ok("order of amounts", fact_operand(Holder::Unit, FactType::Amount), operator.clone(),constant_amount(5)?)?;
        declared_ok("order of numbers", fact_operand(Holder::Unit, FactType::Number), operator.clone(),fact_operand(Holder::Unit, FactType::Number))?;
        declared_ok("order of text", fact_operand(Holder::Unit, FactType::Text), operator.clone(),fact_operand(Holder::Member, FactType::Text))?;
        declared_ok("order of bytes", fact_operand(Holder::Unit, FactType::Bytes), operator.clone(),fact_operand(Holder::Unit, FactType::Bytes))?;
        declared_ok("order of ids", Operand::Identity(Holder::Unit), operator.clone(), Operand::Identity(Holder::Member))?;
        declared_refused("order of flags", fact_operand(Holder::Unit, FactType::YesNo), operator.clone(),fact_operand(Holder::Unit, FactType::YesNo), &Refusal::OperatorNotForType, "JG1322")?;
        declared_refused("order of spans", span_operand(times.clone()), operator.clone(),span_operand(times.clone()), &Refusal::OperatorNotForType, "JG1322")?;
        declared_refused("order of a time and an amount", fact_operand(Holder::Unit, FactType::Time), operator.clone(),constant_amount(5)?, &Refusal::OperandTypesDiffer, "JG1323")?;
    }
    let bounds = |low: Value, high: Value| Operand::Bounds { low, high };
    let between = |left: Operand, right: Operand| Rule::declared(left, Operator::Between, right);
    accepted("between times", between(fact_operand(Holder::Unit, FactType::Time), bounds(FactValue::time(1).map(Value::fact)?, FactValue::time(2).map(Value::fact)?)))?;
    accepted("between texts", between(fact_operand(Holder::Unit, FactType::Text), bounds(FactValue::text("a").map(Value::fact)?, FactValue::text("b").map(Value::fact)?)))?;
    errs("between with its bounds backwards", between(fact_operand(Holder::Unit, FactType::Time), bounds(FactValue::time(2).map(Value::fact)?, FactValue::time(1).map(Value::fact)?)), &Refusal::BoundsNotAscending, "JG1321")?;
    errs("between of flags", between(fact_operand(Holder::Unit, FactType::YesNo), bounds(Value::fact(FactValue::yes_no(false)), Value::fact(FactValue::yes_no(true)))), &Refusal::OperatorNotForType, "JG1322")?;
    errs("between with bounds of another type", between(fact_operand(Holder::Unit, FactType::Time), bounds(FactValue::amount(1).map(Value::fact)?, FactValue::amount(2).map(Value::fact)?)), &Refusal::OperandTypesDiffer, "JG1323")?;
    errs("between with no bounds", between(fact_operand(Holder::Unit, FactType::Time), Operand::ActTime), &Refusal::BoundsMisplaced, "JG1324")?;
    errs("bounds on the left", between(bounds(FactValue::time(1).map(Value::fact)?, FactValue::time(2).map(Value::fact)?), Operand::ActTime), &Refusal::BoundsMisplaced, "JG1324")?;
    declared_refused("bounds under equal", fact_operand(Holder::Unit, FactType::Time), Operator::Equal, bounds(FactValue::time(1).map(Value::fact)?, FactValue::time(2).map(Value::fact)?), &Refusal::BoundsMisplaced, "JG1324")?;
    for operator in [Operator::Overlaps, Operator::Disjoint, Operator::Adjacent] {
        declared_ok("spans of time", span_operand(times.clone()), operator.clone(),span_operand(times.clone()))?;
        declared_ok("spans of amounts", span_operand(amounts.clone()), operator.clone(),span_operand(amounts.clone()))?;
        declared_refused("a time", fact_operand(Holder::Unit, FactType::Time), operator.clone(), Operand::ActTime, &Refusal::OperatorNotForType, "JG1322")?;
        declared_refused("a flag", fact_operand(Holder::Unit, FactType::YesNo), operator.clone(),fact_operand(Holder::Unit, FactType::YesNo), &Refusal::OperatorNotForType, "JG1322")?;
        declared_refused("a span of time and a span of amounts", span_operand(times.clone()), operator.clone(),span_operand(amounts.clone()), &Refusal::OperandTypesDiffer, "JG1323")?;
    }
    declared_ok("a span holds a span", span_operand(times.clone()), Operator::Contains, span_operand(times.clone()))?;
    declared_ok("a span of time holds a time", span_operand(times.clone()), Operator::Contains, Operand::ActTime)?;
    declared_ok("a span of amounts holds an amount", span_operand(amounts.clone()), Operator::Contains, constant_amount(5)?)?;
    declared_refused("a span of time holds an amount", span_operand(times.clone()), Operator::Contains, constant_amount(5)?, &Refusal::OperandTypesDiffer, "JG1323")?;
    declared_refused("a span of amounts holds a time", span_operand(amounts.clone()), Operator::Contains, constant_time(5)?, &Refusal::OperandTypesDiffer, "JG1323")?;
    declared_refused("a time holds a time", fact_operand(Holder::Unit, FactType::Time), Operator::Contains, Operand::ActTime, &Refusal::OperatorNotForType, "JG1322")
}

struct Fixture {
    unit_id: Uuid,
    member_id: Uuid,
    start: Uuid,
    end: Uuid,
    price: Uuid,
    low: Uuid,
    high: Uuid,
    state: Uuid,
    approved: Uuid,
    unit_facts: Vec<Fact>,
    member_facts: Vec<Fact>,
}

fn time_fact(attribute: Uuid, at: i64) -> Result<Fact, Failure> {
    Ok(Fact::of(attribute, FactValue::time(at)?))
}

fn amount_fact(attribute: Uuid, minor: i64) -> Result<Fact, Failure> {
    Ok(Fact::of(attribute, FactValue::amount(minor)?))
}

/// A unit open from 1000 up to 2000 with a price of 500 in a window of 100 up to 900, and a member from 1500 to 1800.
fn fixture(member_from: i64, member_to: i64) -> Result<Fixture, Failure> {
    let (start, end, price, low, high, state, approved) = (attribute(), attribute(), attribute(), attribute(), attribute(), attribute(), attribute());
    Ok(Fixture {
        unit_id: id::issue(),
        member_id: id::issue(),
        start,
        end,
        price,
        low,
        high,
        state,
        approved,
        unit_facts: vec![
            time_fact(start, 1000)?,
            time_fact(end, 2000)?,
            amount_fact(price, 500)?,
            amount_fact(low, 100)?,
            amount_fact(high, 900)?,
            Fact::of(state, FactValue::text("open")?),
            Fact::of(approved, FactValue::yes_no(true)),
        ],
        member_facts: vec![time_fact(start, member_from)?, time_fact(end, member_to)?],
    })
}

impl Fixture {
    fn context(&self, act_time: i64) -> Result<Context<'_>, Refusal> {
        Context::of(self.unit_id, &self.unit_facts, &Member::Present { id: self.member_id, facts: &self.member_facts }, act_time)
    }

    fn fact(holder: Holder, attribute: Uuid, fact_type: FactType) -> Operand {
        Operand::Fact { holder, attribute, fact_type }
    }

    fn unit_span(&self) -> Operand {
        Operand::Span { holder: Holder::Unit, start: self.start, end: self.end, span: SpanType::Time }
    }

    fn member_span(&self) -> Operand {
        Operand::Span { holder: Holder::Member, start: self.start, end: self.end, span: SpanType::Time }
    }
}

fn rule(left: Operand, operator: Operator, right: Operand) -> Result<Rule, Refusal> {
    Rule::declared(left, operator, right)
}

#[test]
fn correct_a_rule_judges_the_facts_of_the_unit_a_member_the_acts_time_and_a_constant_jg1300_to_jg1309() -> Result<(), Failure> {
    let f = fixture(1500, 1800)?;
    let at = f.context(1500)?;
    let early = f.context(500)?;
    let end_of_period = f.context(2000)?;
    // A time fact of the unit against the act's time: no entry before the period opens.
    let opened = rule(Fixture::fact(Holder::Unit, f.start, FactType::Time), Operator::LessThanOrEqual, Operand::ActTime)?;
    holds("the act after the start", judged("opened", opened.check(&at))?)?;
    refused("the act before the start", judged("opened", opened.check(&early))?, &Refusal::MustBeLessOrEqual, "JG1303")?;
    // The act's time inside the unit's own period, half open.
    let inside = rule(f.unit_span(), Operator::Contains, Operand::ActTime)?;
    holds("the act inside the period", judged("inside", inside.check(&at))?)?;
    refused("the act at the end of the period", judged("inside", inside.check(&end_of_period))?, &Refusal::MustContain, "JG1309")?;
    // An amount within stated bounds.
    let in_window = rule(Fixture::fact(Holder::Unit, f.price, FactType::Amount), Operator::Between, Operand::Bounds { low: FactValue::amount(100).map(Value::fact)?, high: FactValue::amount(900).map(Value::fact)? })?;
    holds("a price in the window", judged("window", in_window.check(&at))?)?;
    let out_of_window = rule(Fixture::fact(Holder::Unit, f.price, FactType::Amount), Operator::Between, Operand::Bounds { low: FactValue::amount(600).map(Value::fact)?, high: FactValue::amount(900).map(Value::fact)? })?;
    refused("a price under the window", judged("window", out_of_window.check(&at))?, &Refusal::MustBeBetween, "JG1306")?;
    // A price within the amounts a unit's own two facts span.
    let tier = rule(Operand::Span { holder: Holder::Unit, start: f.low, end: f.high, span: SpanType::Amount }, Operator::Contains, Fixture::fact(Holder::Unit, f.price, FactType::Amount))?;
    holds("a price inside the tier", judged("tier", tier.check(&at))?)?;
    // A text and a flag against stated constants.
    let is_open = rule(Fixture::fact(Holder::Unit, f.state, FactType::Text), Operator::Equal, Operand::Constant(FactValue::text("open").map(Value::fact)?))?;
    holds("state is open", judged("open", is_open.check(&at))?)?;
    let is_closed = rule(Fixture::fact(Holder::Unit, f.state, FactType::Text), Operator::Equal, Operand::Constant(FactValue::text("closed").map(Value::fact)?))?;
    refused("state is not closed", judged("closed", is_closed.check(&at))?, &Refusal::MustBeEqual, "JG1300")?;
    let is_approved = rule(Fixture::fact(Holder::Unit, f.approved, FactType::YesNo), Operator::Equal, Operand::Constant(Value::fact(FactValue::yes_no(true))))?;
    holds("approved", judged("approved", is_approved.check(&at))?)?;
    // Two agents differ (approver is not requester): the unit's id against the member's.
    let differ = rule(Operand::Identity(Holder::Unit), Operator::NotEqual, Operand::Identity(Holder::Member))?;
    holds("two ids differ", judged("differ", differ.check(&at))?)?;
    let same = Context::of(f.unit_id, &f.unit_facts, &Member::Present { id: f.unit_id, facts: &f.member_facts }, 1500)?;
    refused("one id twice", judged("differ", differ.check(&same))?, &Refusal::MustDiffer, "JG1301")
}

#[test]
fn correct_no_overlap_between_the_unit_and_a_member_jg1307_jg1308() -> Result<(), Failure> {
    let clash = fixture(1500, 1800)?;
    let apart = fixture(2000, 3000)?;
    let clash_at = clash.context(1500)?;
    let apart_at = apart.context(1500)?;
    let no_overlap = rule(clash.unit_span(), Operator::Disjoint, clash.member_span())?;
    refused("a member inside the unit's span", judged("disjoint", no_overlap.check(&clash_at))?, &Refusal::MustBeDisjoint, "JG1308")?;
    let no_overlap_after = rule(apart.unit_span(), Operator::Disjoint, apart.member_span())?;
    holds("a member after the unit's span", judged("disjoint", no_overlap_after.check(&apart_at))?)?;
    let must_overlap = rule(clash.unit_span(), Operator::Overlaps, clash.member_span())?;
    holds("a member inside, overlaps", judged("overlaps", must_overlap.check(&clash_at))?)?;
    let must_overlap_after = rule(apart.unit_span(), Operator::Overlaps, apart.member_span())?;
    refused("a member after, overlaps", judged("overlaps", must_overlap_after.check(&apart_at))?, &Refusal::MustOverlap, "JG1307")?;
    let meets = rule(apart.unit_span(), Operator::Adjacent, apart.member_span())?;
    holds("a member that starts where the unit ends", judged("adjacent", meets.check(&apart_at))?)?;
    let meets_inside = rule(clash.unit_span(), Operator::Adjacent, clash.member_span())?;
    refused("a member inside is not adjacent", judged("adjacent", meets_inside.check(&clash_at))?, &Refusal::MustBeAdjacent, "JG1310")
}

#[test]
fn correct_a_fact_not_stated_of_another_type_or_a_span_backwards_is_an_error_not_an_outcome_jg1320_jg1325_jg1326() -> Result<(), Failure> {
    let f = fixture(1500, 1800)?;
    let at = f.context(1500)?;
    let missing = rule(Fixture::fact(Holder::Unit, id::issue(), FactType::Time), Operator::Equal, Operand::ActTime)?;
    errs("an attribute the unit does not state", missing.check(&at), &Refusal::FactMissing, "JG1325")?;
    let wrong_type = rule(Fixture::fact(Holder::Unit, f.price, FactType::Number), Operator::Equal, Operand::Constant(Value::fact(FactValue::number(500))))?;
    errs("an amount read as a number", wrong_type.check(&at), &Refusal::FactTypeWrong, "JG1326")?;
    let no_member = Context::of(f.unit_id, &f.unit_facts, &Member::Absent, 1500)?;
    let of_member = rule(Fixture::fact(Holder::Member, f.start, FactType::Time), Operator::Equal, Operand::ActTime)?;
    errs("a member's fact with no member", of_member.check(&no_member), &Refusal::MemberNotGiven, "JG1346")?;
    let id_of_member = rule(Operand::Identity(Holder::Member), Operator::Equal, Operand::Identity(Holder::Unit))?;
    errs("a member's id with no member", id_of_member.check(&no_member), &Refusal::MemberNotGiven, "JG1346")?;
    let backwards = fixture(1800, 1500)?;
    let spans = rule(backwards.unit_span(), Operator::Disjoint, backwards.member_span())?;
    errs("a member whose end is before its start", spans.check(&backwards.context(1500)?), &Refusal::SpanNotAscending, "JG1320")?;
    errs("an act's time before 1970", Context::of(f.unit_id, &f.unit_facts, &Member::Absent, -1), &Refusal::Unit(base::refusal::Refusal::TimeBeforeEpoch), "JG205")
}

/// The members of a node, each of one kind and state, holding `facts`.
fn members_of<'a>(held: &'a [&'a [Fact]]) -> Vec<NodeMember<'a>> {
    held.iter().map(|facts| NodeMember::of(id::issue(), "booking", "open", facts)).collect()
}

fn node_judged(rule: &Rule, held: &[&[Fact]]) -> Result<Outcome, Refusal> {
    let members = members_of(held);
    rule.check(&Context::of_node(id::issue(), &[], &members, 100)?)
}

#[test]
fn correct_a_node_rule_over_the_members_of_a_node_jg1311_jg1327() -> Result<(), Failure> {
    let (start, end) = (attribute(), attribute());
    let span = Operand::Span { holder: Holder::Member, start, end, span: SpanType::Time };
    let peer = Operand::Span { holder: Holder::Peer, start, end, span: SpanType::Time };
    let node = Rule::declared(span, Operator::Disjoint, peer)?;
    let facts = |from: i64, to: i64| -> Result<Vec<Fact>, Failure> { Ok(vec![time_fact(start, from)?, time_fact(end, to)?]) };
    let (first, second, third, clash) = (facts(10, 20)?, facts(20, 30)?, facts(30, 40)?, facts(15, 25)?);
    holds("members that meet", judged("node", node_judged(&node, &[&third, &first, &second]))?)?;
    refused("members of which two overlap", judged("node", node_judged(&node, &[&third, &first, &second, &clash]))?, &Refusal::MembersOverlap, "JG1311")?;
    errs("a rule over every two members, over a span of the unit", Rule::declared(Operand::Span { holder: Holder::Unit, start, end, span: SpanType::Time }, Operator::Disjoint, Operand::Span { holder: Holder::Peer, start, end, span: SpanType::Time }), &Refusal::NodeRuleNeedsMemberSpan, "JG1327")?;
    errs("a rule over every two members, over a fact", Rule::declared(fact_operand(Holder::Member, FactType::Time), Operator::Disjoint, fact_operand(Holder::Peer, FactType::Time)), &Refusal::NodeRuleNeedsMemberSpan, "JG1327")?;
    let amount_facts = |from: i64, to: i64| -> Result<Vec<Fact>, Failure> { Ok(vec![amount_fact(start, from)?, amount_fact(end, to)?]) };
    let amounts = Rule::declared(Operand::Span { holder: Holder::Member, start, end, span: SpanType::Amount }, Operator::Disjoint, Operand::Span { holder: Holder::Peer, start, end, span: SpanType::Amount })?;
    let (low, high, overlap) = (amount_facts(0, 100)?, amount_facts(100, 500)?, amount_facts(400, 600)?);
    holds("tiers of amounts that meet", judged("tiers", node_judged(&amounts, &[&low, &high]))?)?;
    refused("tiers of amounts that overlap", judged("tiers", node_judged(&amounts, &[&low, &high, &overlap]))?, &Refusal::MembersOverlap, "JG1311")?;
    errs("a member that holds no span", node_judged(&node, &[&[]]), &Refusal::FactMissing, "JG1325")
}

#[test]
fn correct_every_refusal_has_its_own_code_and_a_stored_operator_number_names_one_operator() -> Result<(), Failure> {
    let table = [
        (Refusal::MustBeEqual, "JG1300"),
        (Refusal::MustDiffer, "JG1301"),
        (Refusal::MustBeLess, "JG1302"),
        (Refusal::MustBeLessOrEqual, "JG1303"),
        (Refusal::MustBeGreater, "JG1304"),
        (Refusal::MustBeGreaterOrEqual, "JG1305"),
        (Refusal::MustBeBetween, "JG1306"),
        (Refusal::MustOverlap, "JG1307"),
        (Refusal::MustBeDisjoint, "JG1308"),
        (Refusal::MustContain, "JG1309"),
        (Refusal::MustBeAdjacent, "JG1310"),
        (Refusal::MembersOverlap, "JG1311"),
        (Refusal::SpanNotAscending, "JG1320"),
        (Refusal::BoundsNotAscending, "JG1321"),
        (Refusal::OperatorNotForType, "JG1322"),
        (Refusal::OperandTypesDiffer, "JG1323"),
        (Refusal::BoundsMisplaced, "JG1324"),
        (Refusal::FactMissing, "JG1325"),
        (Refusal::FactTypeWrong, "JG1326"),
        (Refusal::NodeRuleNeedsMemberSpan, "JG1327"),
        (Refusal::SumOverflows, "JG1329"),
        (Refusal::NoMembers, "JG1330"),
        (Refusal::FoldNotForType, "JG1331"),
        (Refusal::OperatorUnknown, "JG1328"),
    ];
    let mut numbers = BTreeSet::new();
    for (refusal, code) in table {
        if refusal.code() != code {
            return Err(Failure::unequal("the refusal's code", code, refusal.code()).within(&refusal));
        }
        if !numbers.insert(refusal.number()) {
            return Err(Failure::missing("number of its own", &(&refusal, refusal.number())));
        }
    }
    let every = [
        Operator::Equal,
        Operator::NotEqual,
        Operator::LessThan,
        Operator::LessThanOrEqual,
        Operator::GreaterThan,
        Operator::GreaterThanOrEqual,
        Operator::Between,
        Operator::Overlaps,
        Operator::Disjoint,
        Operator::Contains,
        Operator::Adjacent,
    ];
    let mut stored = BTreeSet::new();
    for operator in every {
        if Operator::from_number(operator.number()) != Ok(operator.clone()) {
            return Err(Failure::unequal("the operator read back from its number", &operator, &Operator::from_number(operator.number())));
        }
        if !stored.insert(operator.number()) {
            return Err(Failure::missing("number of its own", &(&operator, operator.number())));
        }
    }
    errs("an operator number no operator has", Operator::from_number(0), &Refusal::OperatorUnknown, "JG1328")?;
    errs("the number after the last operator", Operator::from_number(12), &Refusal::OperatorUnknown, "JG1328")
}

fn every_outcome(spans: &[TimeSpan; 3], amounts: &[AmountSpan; 3], ids: &[Uuid; 2]) -> Vec<Outcome> {
    let [a, b, c] = spans;
    let [low, mid, high] = amounts;
    let [first, second] = ids;
    vec![
        Equatable::equal(&5_i64, &6_i64),
        Equatable::not_equal(&true, &false),
        Ordered::less_than("a", "b"),
        Ordered::less_than_or_equal(first, second),
        Ordered::greater_than(&[2_u8][..], &[1_u8][..]),
        Ordered::greater_than_or_equal(&1_i64, &2_i64),
        Ordered::between(&5_i64, &1, &9),
        Ranged::overlaps(a, b),
        Ranged::disjoint(a, c),
        Ranged::contains(a, b),
        Ranged::contains_point(c, 35),
        Ranged::adjacent(a, c),
        Ranged::overlaps(low, mid),
        Ranged::disjoint(mid, high),
        Ranged::contains(low, high),
        Ranged::no_two_overlap(&[a.clone(), b.clone(), c.clone()]),
        Ranged::no_two_overlap(&[low.clone(), mid.clone(), high.clone()]),
    ]
}

struct Operands {
    spans: [TimeSpan; 3],
    amounts: [AmountSpan; 3],
    ids: [Uuid; 2],
}

fn three_spans() -> Result<Operands, Failure> {
    Ok(Operands {
        spans: [TimeSpan::new(10, 20)?, TimeSpan::new(15, 25)?, TimeSpan::new(20, 30)?],
        amounts: [AmountSpan::new(-10, 0)?, AmountSpan::new(-5, 5)?, AmountSpan::new(0, 10)?],
        ids: [id_at(1_000)?, id_at(2_000)?],
    })
}

#[test]
fn deterministic_the_same_operands_give_the_same_outcome_every_time() -> Result<(), Failure> {
    let Operands { spans, amounts, ids } = three_spans()?;
    let first = every_outcome(&spans, &amounts, &ids);
    for repeat in 0..1_000_u32 {
        let again = every_outcome(&spans, &amounts, &ids);
        if again != first {
            return Err(Failure::unequal("the outcomes of the same operands", &first, &again).within(&repeat));
        }
    }
    let f = fixture(1500, 1800)?;
    let judge = rule(f.unit_span(), Operator::Disjoint, f.member_span())?;
    let once = judged("rule", judge.check(&f.context(1500)?))?;
    for repeat in 0..1_000_u32 {
        let again = judged("rule", judge.check(&f.context(1500)?))?;
        if again != once {
            return Err(Failure::unequal("the rule's outcome", &once, &again).within(&repeat));
        }
    }
    Ok(())
}

#[test]
fn deterministic_a_node_check_gives_one_outcome_whatever_the_order_of_its_members() -> Result<(), Failure> {
    let pairs = [(10_i64, 20_i64), (20, 30), (25, 40), (50, 60)];
    let make = |order: &[(i64, i64)]| order.iter().map(|&(from, to)| TimeSpan::new(from, to)).collect::<Result<Vec<_>, _>>();
    let [one, two, three, four] = pairs;
    let orders = [
        [one, two, three, four],
        [two, three, four, one],
        [three, four, one, two],
        [four, one, two, three],
        [four, three, two, one],
        [one, three, two, four],
        [two, one, four, three],
        [three, one, four, two],
    ];
    for order in orders {
        refused(&format!("order {order:?}"), Ranged::no_two_overlap(&make(&order)?), &Refusal::MembersOverlap, "JG1311")?;
    }
    let clear = [(10_i64, 20_i64), (20, 30), (30, 40), (50, 60)];
    let [one, two, three, four] = clear;
    for order in [[one, two, three, four], [four, three, two, one], [two, four, one, three]] {
        holds(&format!("order {order:?}"), Ranged::no_two_overlap(&make(&order)?))?;
    }
    Ok(())
}

#[test]
fn immutable_no_operator_changes_its_operands() -> Result<(), Failure> {
    let Operands { spans, amounts, ids } = three_spans()?;
    let (spans_before, amounts_before, ids_before) = (spans.clone(), amounts.clone(), ids);
    let [first_span, second_span, third_span] = spans.clone();
    let members = vec![third_span, first_span, second_span];
    let members_before = members.clone();
    let mut outcomes = every_outcome(&spans, &amounts, &ids);
    outcomes.push(Ranged::no_two_overlap(&members));
    if outcomes.len() != 18 {
        return Err(Failure::unequal("the count of the outcomes of every_outcome and the extra no_two_overlap", &18, &outcomes.len()));
    }
    let (after, before) = ((spans, amounts, ids), (spans_before, amounts_before, ids_before));
    if after != before {
        return Err(Failure::unequal("the operands after every check", &before, &after));
    }
    if members != members_before {
        return Err(Failure::unequal("the order of the members no_two_overlap was given", &members_before, &members));
    }
    let f = fixture(1500, 1800)?;
    let (unit_held, member_held) = (f.unit_facts.clone(), f.member_facts.clone());
    let judge = rule(f.unit_span(), Operator::Disjoint, f.member_span())?;
    let rule_before = judge.clone();
    let context = f.context(1500)?;
    let _outcome = judged("rule", judge.check(&context))?;
    if f.unit_facts != unit_held || f.member_facts != member_held || judge != rule_before {
        return Err(Failure::unequal("the facts and the rule after a check", &(&unit_held, &member_held, &rule_before), &(&f.unit_facts, &f.member_facts, &judge)));
    }
    Ok(())
}

#[test]
fn load_time_per_check_in_release_is_printed() -> Result<(), Failure> {
    let Operands { spans, amounts, ids } = three_spans()?;
    let checks_per_round = every_outcome(&spans, &amounts, &ids).len();
    let rounds = 100_000_u32;
    let started = std::time::Instant::now();
    let mut holding = 0_u64;
    for _round in 0..rounds {
        for outcome in every_outcome(&spans, &amounts, &ids) {
            holding = holding.checked_add(u64::from(outcome == Outcome::Holds)).ok_or_else(|| Failure::overflow("a count of checks"))?;
        }
    }
    let elapsed = started.elapsed();
    let checks = u64::from(rounds).checked_mul(u64::try_from(checks_per_round)?).ok_or_else(|| Failure::overflow("a count of checks"))?;
    let per_check = elapsed.as_nanos().checked_div(u128::from(checks)).ok_or_else(|| Failure::missing("check run", &checks))?;
    writeln!(std::io::stdout().lock(), "load: {checks} operator checks in {elapsed:?}, {per_check} ns per check, {holding} held")?;

    let f = fixture(1500, 1800)?;
    let judge = rule(f.unit_span(), Operator::Disjoint, f.member_span())?;
    let context = f.context(1500)?;
    let rule_rounds = 100_000_u32;
    let started = std::time::Instant::now();
    for _round in 0..rule_rounds {
        let _outcome = judged("rule", judge.check(&context))?;
    }
    let elapsed = started.elapsed();
    let per_rule = elapsed.as_nanos().checked_div(u128::from(rule_rounds)).ok_or_else(|| Failure::missing("round run", &rule_rounds))?;
    writeln!(std::io::stdout().lock(), "load: {rule_rounds} rule checks (two spans read from facts) in {elapsed:?}, {per_rule} ns per check")?;

    let members: Vec<TimeSpan> = (0..10_000_i64)
        .map(|index| -> Result<TimeSpan, Failure> {
            let from = index.checked_mul(10).ok_or_else(|| Failure::overflow("a span's start"))?;
            let to = from.checked_add(10).ok_or_else(|| Failure::overflow("a span's end"))?;
            Ok(TimeSpan::new(from, to)?)
        })
        .collect::<Result<_, _>>()?;
    let started = std::time::Instant::now();
    let outcome = Ranged::no_two_overlap(&members);
    let elapsed = started.elapsed();
    writeln!(std::io::stdout().lock(), "load: no_two_overlap over {} members in {elapsed:?}", members.len())?;
    holds("10,000 members that meet", outcome)
}
