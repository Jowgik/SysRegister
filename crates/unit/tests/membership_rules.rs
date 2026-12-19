//! One rule type over a node and its members, declared in the Membership kind (founder, 2026-11-18, "does it pass our promises?
//! if yes, do it with agents and box": a rule is operand, one of the eleven operators, operand; an operand is a fact of the
//! node, the count, sum, minimum or maximum of a fact over the node's members filtered by member kind and state, a stated value
//! or the act's time). Judged by the kind's own `judged`, wherever a node changes. Each refusal is checked by its variant, beside
//! its good case.

use base::fact::{Fact, FactType, FactValue};
use base::id::{self, Uuid};
use operators::refusal::Refusal as OperatorRefusal;
use operators::rule::{Filter, Fold, Holder, NodeMember, Operand, Operator, Rule, SpanType};
use operators::span::TimeSpan;
use operators::value::Value;
use unit::membership::{Count, Direction, Membership};
use unit::records::Sensitivity;
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf};

mod common;

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

fn operator(refusal: OperatorRefusal) -> Result<(), Refusal> {
    Err(Refusal::Operator(refusal))
}

/// A kind of nodes with `facts` declared, over the member states `item`, and the rules given.
fn kind(facts: &[Uuid], rules: Vec<Rule>) -> Result<Membership, Refusal> {
    let mut stating = Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["item"], Direction::Flat)?.rule("open", "item", Count::any(), Count::any())?;
    for fact in facts {
        stating = stating.fact(*fact, Sensitivity::NotSensitive)?;
    }
    for rule in rules {
        stating = stating.ruled(rule)?;
    }
    stating.declared()
}

fn node_fact(attribute: Uuid, fact_type: FactType) -> Operand {
    Operand::Fact { holder: Holder::Node, attribute, fact_type }
}

fn fold(function: Fold, attribute: Uuid, fact_type: FactType, filter: Filter) -> Operand {
    Operand::Fold { function, attribute, fact_type, filter }
}

fn amount(attribute: Uuid, minor: i64) -> Result<Fact, String> {
    Ok(Fact::of(attribute, FactValue::amount(minor).map_err(shown)?))
}

fn number(attribute: Uuid, held: i64) -> Fact {
    Fact::of(attribute, FactValue::number(held))
}

fn time(attribute: Uuid, at: i64) -> Result<Fact, String> {
    Ok(Fact::of(attribute, FactValue::time(at).map_err(shown)?))
}

fn constant_amount(minor: i64) -> Result<Operand, String> {
    Ok(Operand::Constant(FactValue::amount(minor).map(Value::fact).map_err(shown)?))
}

fn constant_number(held: i64) -> Operand {
    Operand::Constant(Value::fact(FactValue::number(held)))
}

fn rule(left: Operand, operator: Operator, right: Operand) -> Result<Rule, String> {
    Rule::declared(left, operator, right).map_err(shown)
}

/// One member of kind `line` in state `open`, holding `facts`.
fn line(facts: &[Fact]) -> NodeMember<'_> {
    NodeMember::of(id::issue(), "line", "open", facts)
}

fn judged(kind: &Membership, node_facts: &[Fact], members: &[NodeMember<'_>]) -> Result<(), Refusal> {
    kind.judged(id::issue(), node_facts, members, 1_000)
}

fn expect(what: &str, got: Result<(), Refusal>, want: Result<(), Refusal>) -> Result<(), String> {
    if got == want { Ok(()) } else { Err(format!("{what}: want {want:?}, got {got:?}")) }
}

// Every operator, over the count of members and over a span the node holds.

#[test]
fn every_operator_over_the_count_of_the_members_holds_and_refuses_with_its_own_variant() -> Result<(), String> {
    let facts = [amount(id::issue(), 1)?, amount(id::issue(), 2)?, amount(id::issue(), 3)?];
    let members: Vec<NodeMember<'_>> = facts.iter().map(|each| line(std::slice::from_ref(each))).collect();
    let bounds = |low: i64, high: i64| Operand::Bounds { low: Value::fact(FactValue::number(low)), high: Value::fact(FactValue::number(high)) };
    let table = [
        ("equal", Operator::Equal, constant_number(3), constant_number(4), OperatorRefusal::MustBeEqual),
        ("not equal", Operator::NotEqual, constant_number(4), constant_number(3), OperatorRefusal::MustDiffer),
        ("less than", Operator::LessThan, constant_number(4), constant_number(3), OperatorRefusal::MustBeLess),
        ("less than or equal", Operator::LessThanOrEqual, constant_number(3), constant_number(2), OperatorRefusal::MustBeLessOrEqual),
        ("greater than", Operator::GreaterThan, constant_number(2), constant_number(3), OperatorRefusal::MustBeGreater),
        ("greater than or equal", Operator::GreaterThanOrEqual, constant_number(3), constant_number(4), OperatorRefusal::MustBeGreaterOrEqual),
        ("between", Operator::Between, bounds(2, 3), bounds(4, 5), OperatorRefusal::MustBeBetween),
    ];
    for (name, operator_used, holds, refuses, refusal) in table {
        let good = kind(&[], vec![rule(Operand::Count(Filter::all()), operator_used.clone(), holds)?]).map_err(shown)?;
        let bad = kind(&[], vec![rule(Operand::Count(Filter::all()), operator_used, refuses)?]).map_err(shown)?;
        expect(&format!("{name}, the good case"), judged(&good, &[], &members), Ok(()))?;
        expect(&format!("{name}, the refusal"), judged(&bad, &[], &members), operator(refusal))?;
    }
    Ok(())
}

#[test]
fn every_span_operator_over_a_span_the_node_holds_holds_and_refuses_with_its_own_variant() -> Result<(), String> {
    let (start, end) = (id::issue(), id::issue());
    let facts = [time(start, 10)?, time(end, 20)?];
    let held = Operand::Span { holder: Holder::Node, start, end, span: SpanType::Time };
    let window = |from: i64, to: i64| -> Result<Operand, String> { Ok(Operand::Constant(Value::time_span(TimeSpan::new(from, to).map_err(shown)?))) };
    let table = [
        ("overlaps", Operator::Overlaps, window(15, 25)?, window(20, 30)?, OperatorRefusal::MustOverlap),
        ("disjoint", Operator::Disjoint, window(20, 30)?, window(15, 25)?, OperatorRefusal::MustBeDisjoint),
        ("contains", Operator::Contains, window(12, 18)?, window(15, 25)?, OperatorRefusal::MustContain),
        ("adjacent", Operator::Adjacent, window(20, 30)?, window(25, 30)?, OperatorRefusal::MustBeAdjacent),
    ];
    for (name, operator_used, holds, refuses, refusal) in table {
        let good = kind(&[start, end], vec![rule(held.clone(), operator_used.clone(), holds)?]).map_err(shown)?;
        let bad = kind(&[start, end], vec![rule(held.clone(), operator_used, refuses)?]).map_err(shown)?;
        expect(&format!("{name}, the good case"), judged(&good, &facts, &[]), Ok(()))?;
        expect(&format!("{name}, the refusal"), judged(&bad, &facts, &[]), operator(refusal))?;
    }
    Ok(())
}

// Every operand.

#[test]
fn a_fact_of_the_node_the_act_time_and_a_stated_value_are_operands() -> Result<(), String> {
    let (due, limit) = (id::issue(), id::issue());
    let kind = kind(&[due, limit], vec![
        rule(node_fact(due, FactType::Time), Operator::GreaterThan, Operand::ActTime)?,
        rule(node_fact(limit, FactType::Amount), Operator::LessThanOrEqual, constant_amount(500)?)?,
    ])
    .map_err(shown)?;
    expect("the due time after the act and the limit within", judged(&kind, &[time(due, 2_000)?, amount(limit, 500)?], &[]), Ok(()))?;
    expect("the due time before the act", judged(&kind, &[time(due, 900)?, amount(limit, 500)?], &[]), operator(OperatorRefusal::MustBeGreater))?;
    expect("the limit above the stated value", judged(&kind, &[time(due, 2_000)?, amount(limit, 501)?], &[]), operator(OperatorRefusal::MustBeLessOrEqual))
}

#[test]
fn the_sum_the_count_the_minimum_and_the_maximum_of_the_members_are_operands() -> Result<(), String> {
    let (cost, total, count, low, high) = (id::issue(), id::issue(), id::issue(), id::issue(), id::issue());
    let all = Filter::all();
    let kind = kind(&[total, count, low, high], vec![
        rule(node_fact(total, FactType::Amount), Operator::Equal, fold(Fold::Sum, cost, FactType::Amount, all.clone()))?,
        rule(node_fact(count, FactType::Number), Operator::Equal, Operand::Count(all.clone()))?,
        rule(node_fact(low, FactType::Amount), Operator::Equal, fold(Fold::Minimum, cost, FactType::Amount, all.clone()))?,
        rule(node_fact(high, FactType::Amount), Operator::Equal, fold(Fold::Maximum, cost, FactType::Amount, all))?,
    ])
    .map_err(shown)?;
    let held = [amount(cost, 200)?, amount(cost, 50)?, amount(cost, 300)?];
    let members: Vec<NodeMember<'_>> = held.iter().map(|each| line(std::slice::from_ref(each))).collect();
    let right = [amount(total, 550)?, number(count, 3), amount(low, 50)?, amount(high, 300)?];
    expect("the node states what its members make", judged(&kind, &right, &members), Ok(()))?;
    for (attribute, wrong, refusal) in [(0_usize, amount(total, 549)?, "the sum"), (1, number(count, 4), "the count"), (2, amount(low, 51)?, "the minimum"), (3, amount(high, 299)?, "the maximum")] {
        let mut stated = right.to_vec();
        if let Some(slot) = stated.get_mut(attribute) {
            *slot = wrong;
        }
        expect(&format!("a wrong {refusal}"), judged(&kind, &stated, &members), operator(OperatorRefusal::MustBeEqual))?;
    }
    Ok(())
}

#[test]
fn the_members_are_filtered_by_their_kind_and_their_state() -> Result<(), String> {
    let (cost, open_total, all_total) = (id::issue(), id::issue(), id::issue());
    let kind = kind(&[open_total, all_total], vec![
        rule(node_fact(open_total, FactType::Amount), Operator::Equal, fold(Fold::Sum, cost, FactType::Amount, Filter::all().of_kind("line").map_err(shown)?.in_state("open").map_err(shown)?))?,
        rule(node_fact(all_total, FactType::Amount), Operator::Equal, fold(Fold::Sum, cost, FactType::Amount, Filter::all()))?,
    ])
    .map_err(shown)?;
    let (a, b, c) = ([amount(cost, 100)?], [amount(cost, 20)?], [amount(cost, 3)?]);
    let members = [NodeMember::of(id::issue(), "line", "open", &a), NodeMember::of(id::issue(), "line", "frozen", &b), NodeMember::of(id::issue(), "tax", "open", &c)];
    expect("only the open lines are summed, then every member", judged(&kind, &[amount(open_total, 100)?, amount(all_total, 123)?], &members), Ok(()))?;
    expect("the open lines taken with a frozen one", judged(&kind, &[amount(open_total, 120)?, amount(all_total, 123)?], &members), operator(OperatorRefusal::MustBeEqual))
}

// Empty members, a sum past the range, a fact a member lacks.

#[test]
fn over_no_member_a_sum_and_a_count_are_zero_and_a_minimum_and_a_maximum_refuse() -> Result<(), String> {
    let cost = id::issue();
    let zero_sum = kind(&[], vec![rule(fold(Fold::Sum, cost, FactType::Amount, Filter::all()), Operator::Equal, constant_amount(0)?)?]).map_err(shown)?;
    let zero_count = kind(&[], vec![rule(Operand::Count(Filter::all()), Operator::Equal, constant_number(0))?]).map_err(shown)?;
    let least = kind(&[], vec![rule(fold(Fold::Minimum, cost, FactType::Amount, Filter::all()), Operator::GreaterThanOrEqual, constant_amount(0)?)?]).map_err(shown)?;
    let most = kind(&[], vec![rule(fold(Fold::Maximum, cost, FactType::Amount, Filter::all()), Operator::GreaterThanOrEqual, constant_amount(0)?)?]).map_err(shown)?;
    expect("a sum over none is 0", judged(&zero_sum, &[], &[]), Ok(()))?;
    expect("a count over none is 0", judged(&zero_count, &[], &[]), Ok(()))?;
    expect("a minimum over none refuses", judged(&least, &[], &[]), operator(OperatorRefusal::NoMembers))?;
    expect("a maximum over none refuses", judged(&most, &[], &[]), operator(OperatorRefusal::NoMembers))?;
    let held = [amount(cost, 7)?];
    let one = [line(&held)];
    expect("the same minimum over one member holds", judged(&least, &[], &one), Ok(()))?;
    expect("the same maximum over one member holds", judged(&most, &[], &one), Ok(()))
}

#[test]
fn a_sum_past_the_range_of_an_integer_is_refused_and_a_sum_within_it_holds() -> Result<(), String> {
    let cost = id::issue();
    let kind = kind(&[], vec![rule(fold(Fold::Sum, cost, FactType::Number, Filter::all()), Operator::GreaterThan, constant_number(0))?]).map_err(shown)?;
    let (big, small, zero) = ([number(cost, i64::MAX)], [number(cost, 1)], [number(cost, 0)]);
    let within = [line(&big), line(&zero)];
    let past = [line(&big), line(&small)];
    expect("the largest number and zero", judged(&kind, &[], &within), Ok(()))?;
    expect("the largest number and one", judged(&kind, &[], &past), operator(OperatorRefusal::SumOverflows))
}

#[test]
fn a_member_that_lacks_the_fact_an_operand_reads_is_refused() -> Result<(), String> {
    let cost = id::issue();
    let kind = kind(&[], vec![rule(fold(Fold::Sum, cost, FactType::Amount, Filter::all()), Operator::GreaterThanOrEqual, constant_amount(0)?)?]).map_err(shown)?;
    let held = [amount(cost, 5)?];
    expect("every member holds it", judged(&kind, &[], &[line(&held)]), Ok(()))?;
    expect("one member holds none", judged(&kind, &[], &[line(&held), line(&[])]), operator(OperatorRefusal::FactMissing))
}

// The declaration: what the kind takes and what it refuses.

#[test]
fn a_fold_of_a_type_it_cannot_fold_and_a_fact_of_a_unit_or_a_member_are_refused_at_declaration() -> Result<(), String> {
    let (note, cost, undeclared) = (id::issue(), id::issue(), id::issue());
    let sum_of_text = Rule::declared(fold(Fold::Sum, note, FactType::Text, Filter::all()), Operator::Equal, constant_number(0));
    if sum_of_text != Err(OperatorRefusal::FoldNotForType) {
        return Err(format!("a sum of text: {sum_of_text:?}"));
    }
    let unit_fact = rule(Operand::Fact { holder: Holder::Unit, attribute: cost, fact_type: FactType::Amount }, Operator::Equal, constant_amount(1)?)?;
    let member_fact = rule(Operand::Fact { holder: Holder::Member, attribute: cost, fact_type: FactType::Amount }, Operator::Equal, constant_amount(1)?)?;
    let outside = rule(node_fact(undeclared, FactType::Amount), Operator::Equal, constant_amount(1)?)?;
    let good = rule(node_fact(cost, FactType::Amount), Operator::Equal, constant_amount(1)?)?;
    let declared = |rule: Rule| kind(&[cost], vec![rule]).map(|_kept| ());
    expect("a fact of the node the kind declares", declared(good.clone()), Ok(()))?;
    expect("a fact of a unit", declared(unit_fact), Err(Refusal::RuleOutsideNode))?;
    expect("a fact of one member", declared(member_fact), Err(Refusal::RuleOutsideNode))?;
    expect("a fact of the node the kind does not declare", declared(outside), Err(Refusal::AttributeNotInKind))?;
    expect("the same rule twice", kind(&[cost], vec![good.clone(), good]).map(|_kept| ()), Err(Refusal::RuleRepeated))
}

#[test]
fn the_rules_are_stored_with_the_kind_and_read_back_judging_the_same() -> Result<(), String> {
    let (cost, total) = (id::issue(), id::issue());
    let made = kind(&[total], vec![
        rule(node_fact(total, FactType::Amount), Operator::Equal, fold(Fold::Sum, cost, FactType::Amount, Filter::all().of_kind("line").map_err(shown)?.in_state("open").map_err(shown)?))?,
        rule(Operand::Count(Filter::all()), Operator::GreaterThanOrEqual, constant_number(1))?,
    ])
    .map_err(shown)?;
    let (_shelf, version) = Shelf::<Membership>::of(id::issue()).declared("bill", made.clone()).map_err(shown)?;
    let back = common::read::<Membership>(Class::Membership.number(), version.name(), version.version(), &version.encoded()).map_err(shown)?;
    let held = [amount(cost, 40)?];
    let members = [line(&held)];
    expect("the read-back kind judges a bill that holds", judged(back.body(), &[amount(total, 40)?], &members), Ok(()))?;
    expect("the read-back kind judges a bill that does not", judged(back.body(), &[amount(total, 41)?], &members), operator(OperatorRefusal::MustBeEqual))?;
    if *back.body() == made && back.body().node_rules().each().count() == 2 { Ok(()) } else { Err(String::from("the stored kind lost or changed its rules")) }
}

// The acceptance cases of docs/design/acceptance-cases.md that are rules over a node and its members.

#[test]
fn case_45_a_bill_total_equals_the_sum_of_its_lines() -> Result<(), String> {
    let (price, total) = (id::issue(), id::issue());
    let kind = kind(&[total], vec![rule(node_fact(total, FactType::Amount), Operator::Equal, fold(Fold::Sum, price, FactType::Amount, Filter::all().of_kind("line").map_err(shown)?))?]).map_err(shown)?;
    let held = [amount(price, 1_200)?, amount(price, 800)?];
    let members = [line(&held[..1]), line(&held[1..])];
    expect("a total of 2000 against lines of 1200 and 800", judged(&kind, &[amount(total, 2_000)?], &members), Ok(()))?;
    expect("a total of 1900", judged(&kind, &[amount(total, 1_900)?], &members), operator(OperatorRefusal::MustBeEqual))
}

#[test]
fn case_44_the_winning_bid_is_the_highest_of_the_bids() -> Result<(), String> {
    let (bid, winning, reserve) = (id::issue(), id::issue(), id::issue());
    let bids = Filter::all().of_kind("bid").map_err(shown)?;
    let kind = kind(&[winning, reserve], vec![
        rule(node_fact(winning, FactType::Amount), Operator::Equal, fold(Fold::Maximum, bid, FactType::Amount, bids.clone()))?,
        rule(fold(Fold::Minimum, bid, FactType::Amount, bids), Operator::GreaterThanOrEqual, node_fact(reserve, FactType::Amount))?,
    ])
    .map_err(shown)?;
    let held = [amount(bid, 150)?, amount(bid, 400)?, amount(bid, 250)?];
    let members: Vec<NodeMember<'_>> = held.iter().map(|each| NodeMember::of(id::issue(), "bid", "open", std::slice::from_ref(each))).collect();
    expect("the winning bid is the highest and every bid is over the reserve", judged(&kind, &[amount(winning, 400)?, amount(reserve, 100)?], &members), Ok(()))?;
    expect("the winning bid is not the highest", judged(&kind, &[amount(winning, 250)?, amount(reserve, 100)?], &members), operator(OperatorRefusal::MustBeEqual))?;
    expect("a bid under the reserve", judged(&kind, &[amount(winning, 400)?, amount(reserve, 200)?], &members), operator(OperatorRefusal::MustBeGreaterOrEqual))
}

#[test]
fn case_62_the_allocations_of_a_payment_do_not_pass_it() -> Result<(), String> {
    let (share, paid) = (id::issue(), id::issue());
    let kind = kind(&[paid], vec![rule(fold(Fold::Sum, share, FactType::Amount, Filter::all().of_kind("allocation").map_err(shown)?), Operator::LessThanOrEqual, node_fact(paid, FactType::Amount))?]).map_err(shown)?;
    let held = [amount(share, 600)?, amount(share, 400)?];
    let members: Vec<NodeMember<'_>> = held.iter().map(|each| NodeMember::of(id::issue(), "allocation", "open", std::slice::from_ref(each))).collect();
    expect("allocations of 1000 against a payment of 1000", judged(&kind, &[amount(paid, 1_000)?], &members), Ok(()))?;
    expect("allocations of 1000 against a payment of 999", judged(&kind, &[amount(paid, 999)?], &members), operator(OperatorRefusal::MustBeLessOrEqual))
}

#[test]
fn case_9_no_two_bookings_of_a_node_overlap() -> Result<(), String> {
    let (from, to) = (id::issue(), id::issue());
    let span = |holder: Holder| Operand::Span { holder, start: from, end: to, span: SpanType::Time };
    let kind = kind(&[], vec![rule(span(Holder::Member), Operator::Disjoint, span(Holder::Peer))?]).map_err(shown)?;
    let (first, second, third, clash) = ([time(from, 10)?, time(to, 20)?], [time(from, 20)?, time(to, 30)?], [time(from, 30)?, time(to, 40)?], [time(from, 15)?, time(to, 25)?]);
    expect("bookings that meet", judged(&kind, &[], &[line(&third), line(&first), line(&second)]), Ok(()))?;
    expect("a booking over two others", judged(&kind, &[], &[line(&third), line(&first), line(&second), line(&clash)]), operator(OperatorRefusal::MembersOverlap))
}
