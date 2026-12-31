//! Rules an entity kind declares over its facts with the generic operators (founder, 2026-11-17: "but, we can't keep adding
//! rules. that's the vertical trap we fell with jowgik core and loopency."; "do you get the idea of generic. we define set of
//! generic operations allowed. the kinds and values will be only compared."), judged when a unit is started or changed. Each
//! good case has its refusal beside it.

use unit::records::Stateful;
use base::fact::{Fact, FactType, FactValue};
use base::id::{self, Uuid};
use operators::refusal::Refusal as OperatorRefusal;
use operators::rule::{Context, Holder, Member, Operand, Operator, Rule};
use operators::value::Value;
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf};

use support::failure::Failure;

mod common;
mod tamper;

fn fact(holder: Holder, attribute: Uuid, fact_type: FactType) -> Operand {
    Operand::Fact { holder, attribute, fact_type }
}

/// A bid-like kind: `amount` must be above `floor`, and `amount` must be at least 100.
fn kind(state: Uuid, amount: Uuid, floor: Uuid) -> Result<Entity, Refusal> {
    let above = Rule::declared(fact(Holder::Unit, amount, FactType::Amount), Operator::GreaterThan, fact(Holder::Unit, floor, FactType::Amount))?;
    let least = Rule::declared(fact(Holder::Unit, amount, FactType::Amount), Operator::GreaterThanOrEqual, Operand::Constant(FactValue::amount(100).map(Value::fact)?)).map_err(Refusal::from)?;
    Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.with(amount, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(floor, Sensitivity::NotSensitive))
        .and_then(|entity| entity.ruled(above))
        .and_then(|entity| entity.ruled(least))
}

fn facts(amount: (Uuid, i64), floor: (Uuid, i64)) -> Result<Vec<Fact>, Refusal> {
    Ok(vec![
        Fact::of(amount.0, FactValue::amount(amount.1)?),
        Fact::of(floor.0, FactValue::amount(floor.1)?),
    ])
}

fn judged(entity: &Entity, stated: &[Fact]) -> Result<Result<(), Refusal>, Refusal> {
    let context = Context::of(id::issue(), stated, &Member::Absent, 1_000_000)?;
    Ok(entity.judged(&context))
}

#[test]
fn enforced_entity_rules_a_unit_that_breaks_a_declared_rule_is_refused_with_the_operators_own_code() -> Result<(), Failure> {
    let (state, amount, floor) = (id::issue(), id::issue(), id::issue());
    let entity = kind(state, amount, floor)?;
    let results = (
        judged(&entity, &facts((amount, 150), (floor, 120))?)?,
        judged(&entity, &facts((amount, 120), (floor, 120))?)?,
        judged(&entity, &facts((amount, 90), (floor, 50))?)?,
    );
    let expected = (Ok(()), Err(Refusal::Operator(OperatorRefusal::MustBeGreater)), Err(Refusal::Operator(OperatorRefusal::MustBeGreaterOrEqual)));
    if results == expected { Ok(()) } else { Err(Failure::unequal("holds, equal refused, below the least refused", &expected, &results)) }
}

#[test]
fn enforced_entity_rules_a_fact_a_rule_reads_that_is_not_stated_or_of_another_type_refuses_the_act() -> Result<(), Failure> {
    let (state, amount, floor) = (id::issue(), id::issue(), id::issue());
    let entity = kind(state, amount, floor)?;
    let missing = vec![Fact::of(amount, FactValue::amount(150)?)];
    let wrong = vec![Fact::of(amount, FactValue::amount(150)?), Fact::of(floor, FactValue::number(1))];
    let results = (judged(&entity, &missing)?, judged(&entity, &wrong)?);
    let expected = (Err(Refusal::Operator(OperatorRefusal::FactMissing)), Err(Refusal::Operator(OperatorRefusal::FactTypeWrong)));
    if results == expected { Ok(()) } else { Err(Failure::unequal("a missing fact and a fact of another type refused", &expected, &results)) }
}

#[test]
fn correct_entity_rules_a_rule_over_a_fact_the_kind_does_not_describe_is_refused_jg1205() -> Result<(), Failure> {
    let (state, amount) = (id::issue(), id::issue());
    let rule = Rule::declared(fact(Holder::Unit, amount, FactType::Amount), Operator::GreaterThan, Operand::Constant(FactValue::amount(1).map(Value::fact)?)).map_err(Refusal::from)?;
    let kind = Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)?;
    let member_rule = Rule::declared(fact(Holder::Member, amount, FactType::Amount), Operator::GreaterThan, Operand::Constant(FactValue::amount(1).map(Value::fact)?)).map_err(Refusal::from)?;
    let results = (kind.clone().ruled(rule).map(|_entity| ()), kind.ruled(member_rule).map(|_entity| ()));
    if results == (Err(Refusal::AttributeNotInKind), Ok(())) { Ok(()) } else { Err(Failure::unequal("a unit fact undescribed refused, a member's fact left to its kind", &Refusal::AttributeNotInKind, &results)) }
}

#[test]
fn correct_entity_rules_a_rule_declared_twice_is_refused_jg1239() -> Result<(), Failure> {
    let (state, amount) = (id::issue(), id::issue());
    let rule = Rule::declared(fact(Holder::Unit, amount, FactType::Amount), Operator::GreaterThan, Operand::Constant(FactValue::amount(1).map(Value::fact)?)).map_err(Refusal::from)?;
    let once = Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|entity| entity.with(amount, Sensitivity::NotSensitive)).and_then(|entity| entity.ruled(rule.clone()))?;
    let twice = once.clone().ruled(rule).map(|_entity| ());
    if twice == Err(Refusal::RuleRepeated) && once.rules().each().count() == 1 { Ok(()) } else { Err(Failure::unequal("a rule declared twice, one kept", &(Refusal::RuleRepeated, 1), &(twice, once.rules().each().count()))) }
}

#[test]
fn ssot_entity_rules_the_rules_read_back_are_the_declared_ones_in_the_order_declared() -> Result<(), Failure> {
    let (state, amount, floor) = (id::issue(), id::issue(), id::issue());
    let declared = kind(state, amount, floor)?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("bid", declared.clone())?;
    let back = common::read::<Entity>(Class::Entity.number(), version.name(), version.version(), &version.encoded())?;
    if *back.body() == declared && back.body().rules().each().count() == 2 { Ok(()) } else { Err(Failure::unequal("the kind read back with its two rules", &declared, back.body())) }
}

#[test]
fn deterministic_entity_rules_the_same_unit_gives_the_same_judgement_every_time() -> Result<(), Failure> {
    let (state, amount, floor) = (id::issue(), id::issue(), id::issue());
    let entity = kind(state, amount, floor)?;
    let stated = facts((amount, 90), (floor, 50))?;
    let first = judged(&entity, &stated)?;
    for _each in 0_i32..50_i32 {
        let again = judged(&entity, &stated)?;
        if again != first {
            return Err(Failure::unequal("the judgement of the same unit, run again", &first, &again));
        }
    }
    let (_shelf, one) = Shelf::<Entity>::of(id::issue()).declared("bid", entity.clone())?;
    let (_other, two) = Shelf::<Entity>::of(id::issue()).declared("bid", entity)?;
    if one.encoded() == two.encoded() { Ok(()) } else { Err(Failure::unequal("one kind written twice", &one.encoded(), &two.encoded())) }
}

#[test]
fn compatible_entity_rules_a_kind_with_no_rule_is_written_as_it_was_and_a_body_written_before_rules_is_read() -> Result<(), Failure> {
    let (state, note) = (id::issue(), id::issue());
    let plain = Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|entity| entity.with(note, Sensitivity::Sensitive))?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("person", plain.clone())?;
    // The body ends with the value mark 0 and no trailer: the form before rules existed.
    let before = version.encoded();
    let back = common::read::<Entity>(Class::Entity.number(), "person", 1, &before)?;
    if before.ends_with(&[0]) && back.body() == &plain && back.body().rules().each().next().is_none() { Ok(()) } else { Err(Failure::unequal("a kind with no rule, its body ending in 0", &plain, &(before, back.body()))) }
}

#[test]
fn correct_entity_rules_a_stored_body_with_a_rule_no_operator_can_judge_or_a_zero_count_is_refused() -> Result<(), Failure> {
    let (state, amount) = (id::issue(), id::issue());
    let plain = Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|entity| entity.with(amount, Sensitivity::NotSensitive))?;
    let rule = Rule::declared(fact(Holder::Unit, amount, FactType::Amount), Operator::GreaterThan, Operand::Constant(FactValue::amount(1).map(Value::fact)?)).map_err(Refusal::from)?;
    let ruled = plain.clone().ruled(rule)?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("bid", ruled)?;
    let (_shelf, bare) = Shelf::<Entity>::of(id::issue()).declared("bid", plain)?;
    let zero = [bare.encoded(), 0_usize.to_be_bytes().to_vec()].concat();
    // Operator 5 (greater than) becomes 9 (disjoint), which no amount takes: the operator's number follows the left operand, the
    // fact `amount` of the type Amount.
    let body = version.encoded();
    let left = [amount.as_bytes().as_slice(), &FactType::Amount.number().to_be_bytes()].concat();
    let broken = tamper::replaced(&body, &[left.as_slice(), &5_i64.to_be_bytes()].concat(), &[left.as_slice(), &9_i64.to_be_bytes()].concat());
    let results = (
        common::read::<Entity>(Class::Entity.number(), "bid", 1, &broken).map(|_read| ()),
        common::read::<Entity>(Class::Entity.number(), "bid", 1, &zero).map(|_read| ()),
    );
    let expected = (Err(Refusal::Operator(OperatorRefusal::OperatorNotForType)), Err(Refusal::Unit(base::refusal::Refusal::BodyMalformed)));
    if broken != body && results == expected { Ok(()) } else { Err(Failure::unequal("a rule no operator can judge, and a zero count", &expected, &results)) }
}

#[test]
fn correct_a_backorder_bound_is_a_rule_over_a_holding_the_kind_allows_to_owe() -> Result<(), Failure> {
    let (state, floor) = (id::issue(), id::issue());
    let measure = id::issue();
    let within = Rule::declared(
        Operand::Holding { holder: Holder::Unit, measure },
        Operator::GreaterThanOrEqual,
        fact(Holder::Unit, floor, FactType::Amount),
    )
    .map_err(Refusal::from)?;
    let kind = Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)?
        .with(floor, Sensitivity::NotSensitive)?
        .valued(record::value::Sides::declare(record::value::Permit::Allowed, record::value::Permit::Refused))
        .measuring(measure)?
        .ruled(within)?;
    let unit = id::issue();
    let floor_fact = Fact::of(floor, FactValue::amount(-10)?);
    let check = |balance: i64| -> Result<Result<(), Refusal>, Refusal> {
        let context = Context::of(unit, std::slice::from_ref(&floor_fact), &Member::Absent, 1_000_000)?.with_balances(&[operators::rule::Balance::of(unit, measure, balance)]);
        Ok(kind.judged(&context))
    };
    let results = (check(-5)?, check(-10)?, check(-11)?);
    let want: (Result<(), Refusal>, Result<(), Refusal>, Result<(), Refusal>) = (Ok(()), Ok(()), Err(Refusal::Operator(OperatorRefusal::MustBeGreaterOrEqual)));
    if results == want { Ok(()) } else { Err(Failure::unequal("a backorder held to the floor fact", &want, &results)) }
}
