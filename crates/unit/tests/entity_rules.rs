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

mod common;
mod tamper;

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

fn fact(holder: Holder, attribute: Uuid, fact_type: FactType) -> Operand {
    Operand::Fact { holder, attribute, fact_type }
}

/// A bid-like kind: `amount` must be above `floor`, and `amount` must be at least 100.
fn kind(state: Uuid, amount: Uuid, floor: Uuid) -> Result<Entity, String> {
    let above = Rule::declared(fact(Holder::Unit, amount, FactType::Amount), Operator::GreaterThan, fact(Holder::Unit, floor, FactType::Amount)).map_err(shown)?;
    let least = Rule::declared(fact(Holder::Unit, amount, FactType::Amount), Operator::GreaterThanOrEqual, Operand::Constant(FactValue::amount(100).map(Value::fact).map_err(shown)?)).map_err(shown)?;
    Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.with(amount, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(floor, Sensitivity::NotSensitive))
        .and_then(|entity| entity.ruled(above))
        .and_then(|entity| entity.ruled(least))
        .map_err(shown)
}

fn facts(amount: (Uuid, i64), floor: (Uuid, i64)) -> Result<Vec<Fact>, String> {
    Ok(vec![
        Fact::of(amount.0, FactValue::amount(amount.1).map_err(shown)?),
        Fact::of(floor.0, FactValue::amount(floor.1).map_err(shown)?),
    ])
}

fn judged(entity: &Entity, stated: &[Fact]) -> Result<Result<(), Refusal>, String> {
    let context = Context::of(id::issue(), stated, Member::Absent, 1_000_000).map_err(shown)?;
    Ok(entity.judged(&context))
}

#[test]
fn enforced_entity_rules_a_unit_that_breaks_a_declared_rule_is_refused_with_the_operators_own_code() -> Result<(), String> {
    let (state, amount, floor) = (id::issue(), id::issue(), id::issue());
    let entity = kind(state, amount, floor)?;
    let results = (
        judged(&entity, &facts((amount, 150), (floor, 120))?)?,
        judged(&entity, &facts((amount, 120), (floor, 120))?)?,
        judged(&entity, &facts((amount, 90), (floor, 50))?)?,
    );
    let expected = (Ok(()), Err(Refusal::Operator(OperatorRefusal::MustBeGreater)), Err(Refusal::Operator(OperatorRefusal::MustBeGreaterOrEqual)));
    if results == expected { Ok(()) } else { Err(format!("holds, equal refused, below the least refused: got {results:?}")) }
}

#[test]
fn enforced_entity_rules_a_fact_a_rule_reads_that_is_not_stated_or_of_another_type_refuses_the_act() -> Result<(), String> {
    let (state, amount, floor) = (id::issue(), id::issue(), id::issue());
    let entity = kind(state, amount, floor)?;
    let missing = vec![Fact::of(amount, FactValue::amount(150).map_err(shown)?)];
    let wrong = vec![Fact::of(amount, FactValue::amount(150).map_err(shown)?), Fact::of(floor, FactValue::number(1))];
    let results = (judged(&entity, &missing)?, judged(&entity, &wrong)?);
    let expected = (Err(Refusal::Operator(OperatorRefusal::FactMissing)), Err(Refusal::Operator(OperatorRefusal::FactTypeWrong)));
    if results == expected { Ok(()) } else { Err(format!("a missing fact and a fact of another type refused: got {results:?}")) }
}

#[test]
fn correct_entity_rules_a_rule_over_a_fact_the_kind_does_not_describe_is_refused_jg1205() -> Result<(), String> {
    let (state, amount) = (id::issue(), id::issue());
    let rule = Rule::declared(fact(Holder::Unit, amount, FactType::Amount), Operator::GreaterThan, Operand::Constant(FactValue::amount(1).map(Value::fact).map_err(shown)?)).map_err(shown)?;
    let kind = Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?;
    let member_rule = Rule::declared(fact(Holder::Member, amount, FactType::Amount), Operator::GreaterThan, Operand::Constant(FactValue::amount(1).map(Value::fact).map_err(shown)?)).map_err(shown)?;
    let results = (kind.clone().ruled(rule).map(|_entity| ()), kind.ruled(member_rule).map(|_entity| ()));
    if results == (Err(Refusal::AttributeNotInKind), Ok(())) { Ok(()) } else { Err(format!("a unit fact undescribed refused, a member's fact left to its kind: got {results:?}")) }
}

#[test]
fn correct_entity_rules_a_rule_declared_twice_is_refused_jg1239() -> Result<(), String> {
    let (state, amount) = (id::issue(), id::issue());
    let rule = Rule::declared(fact(Holder::Unit, amount, FactType::Amount), Operator::GreaterThan, Operand::Constant(FactValue::amount(1).map(Value::fact).map_err(shown)?)).map_err(shown)?;
    let once = Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|entity| entity.with(amount, Sensitivity::NotSensitive)).and_then(|entity| entity.ruled(rule.clone())).map_err(shown)?;
    let twice = once.clone().ruled(rule).map(|_entity| ());
    if twice == Err(Refusal::RuleRepeated) && once.rules().each().count() == 1 { Ok(()) } else { Err(format!("got {twice:?}")) }
}

#[test]
fn ssot_entity_rules_the_rules_read_back_are_the_declared_ones_in_the_order_declared() -> Result<(), String> {
    let (state, amount, floor) = (id::issue(), id::issue(), id::issue());
    let declared = kind(state, amount, floor)?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("bid", declared.clone()).map_err(shown)?;
    let back = common::read::<Entity>(Class::Entity.number(), version.name(), version.version(), &version.encoded()).map_err(shown)?;
    if *back.body() == declared && back.body().rules().each().count() == 2 { Ok(()) } else { Err(format!("read back {:?}", back.body().rules())) }
}

#[test]
fn deterministic_entity_rules_the_same_unit_gives_the_same_judgement_every_time() -> Result<(), String> {
    let (state, amount, floor) = (id::issue(), id::issue(), id::issue());
    let entity = kind(state, amount, floor)?;
    let stated = facts((amount, 90), (floor, 50))?;
    let first = judged(&entity, &stated)?;
    for _each in 0..50 {
        if judged(&entity, &stated)? != first {
            return Err("a judgement changed between two runs of the same unit".to_owned());
        }
    }
    let (_shelf, one) = Shelf::<Entity>::of(id::issue()).declared("bid", entity.clone()).map_err(shown)?;
    let (_other, two) = Shelf::<Entity>::of(id::issue()).declared("bid", entity).map_err(shown)?;
    if one.encoded() == two.encoded() { Ok(()) } else { Err("one kind written two ways".to_owned()) }
}

#[test]
fn compatible_entity_rules_a_kind_with_no_rule_is_written_as_it_was_and_a_body_written_before_rules_is_read() -> Result<(), String> {
    let (state, note) = (id::issue(), id::issue());
    let plain = Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|entity| entity.with(note, Sensitivity::Sensitive)).map_err(shown)?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("person", plain.clone()).map_err(shown)?;
    // The body ends with the value mark 0 and no trailer: the form before rules existed.
    let before = version.encoded();
    let back = common::read::<Entity>(Class::Entity.number(), "person", 1, &before).map_err(shown)?;
    if before.ends_with(&[0]) && back.body() == &plain && back.body().rules().each().next().is_none() { Ok(()) } else { Err(format!("got {before:?}")) }
}

#[test]
fn correct_entity_rules_a_stored_body_with_a_rule_no_operator_can_judge_or_a_zero_count_is_refused() -> Result<(), String> {
    let (state, amount) = (id::issue(), id::issue());
    let plain = Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|entity| entity.with(amount, Sensitivity::NotSensitive)).map_err(shown)?;
    let rule = Rule::declared(fact(Holder::Unit, amount, FactType::Amount), Operator::GreaterThan, Operand::Constant(FactValue::amount(1).map(Value::fact).map_err(shown)?)).map_err(shown)?;
    let ruled = plain.clone().ruled(rule).map_err(shown)?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("bid", ruled).map_err(shown)?;
    let (_shelf, bare) = Shelf::<Entity>::of(id::issue()).declared("bid", plain).map_err(shown)?;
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
    if broken != body && results == expected { Ok(()) } else { Err(format!("got {results:?}")) }
}
