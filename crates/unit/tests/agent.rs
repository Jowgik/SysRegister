//! The agent kind (founder, 2026-11-18: "yes" to "is Agent a generic unit kind in the crates"; "1. every actor"; "for jowgik api,
//! it doesn't matter if a person or company or ai is working. all goes through under the same 15 bars and grants"): one kind for
//! every actor, its facts declared with their marks as an entity's are, read back by the one codec. Each good case has its
//! refusal beside it.

use unit::records::Stateful;
use base::fact::{Fact, FactType, FactValue};
use base::id::{self, Uuid};
use operators::refusal::Refusal as OperatorRefusal;
use operators::rule::{Context, Holder, Member, Operand, Operator, Rule};
use operators::value::Value;
use unit::agent::Agent;
use unit::records::{Describes, Sensitivity};
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf};
use std::collections::BTreeMap;

mod common;

/// The attribute every agent kind of these tests states its state by.
const STATE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0a01);

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

fn person(name: Uuid, phone: Uuid) -> Result<Agent, String> {
    Agent::new(STATE, "active", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?.with(name, Sensitivity::Sensitive).map_err(shown)?.with(phone, Sensitivity::Sensitive).map_err(shown)
}

#[test]
fn correct_agent_is_declared_with_its_facts_and_refuses_a_fact_stated_twice_jg1204() -> Result<(), String> {
    let (name, phone) = (id::issue(), id::issue());
    let kind = person(name, phone)?;
    let twice = kind.clone().with(name, Sensitivity::NotSensitive).err();
    let declared = Shelf::<Agent>::of(id::issue()).declared("agent", kind).map(|(_shelf, version)| version.version()).map_err(shown)?;
    if declared == 1 && twice == Some(Refusal::AttributeRepeated) { Ok(()) } else { Err(format!("version 1 and a repeat refused, got {declared} and {twice:?}")) }
}

#[test]
fn correct_agent_a_fact_the_kind_does_not_describe_is_refused_jg1205() -> Result<(), String> {
    let (name, phone) = (id::issue(), id::issue());
    let kind = person(name, phone)?;
    let stated = FactValue::text("Rahim").map_err(shown)?;
    let results = (kind.describes(BTreeMap::from([(name, stated.clone())]).keys()), kind.describes(BTreeMap::from([(id::issue(), stated)]).keys()));
    if results == (Ok(()), Err(Refusal::AttributeNotInKind)) { Ok(()) } else { Err(format!("a described fact held, an undescribed refused: got {results:?}")) }
}

#[test]
fn ssot_agent_the_kind_read_back_is_the_declared_one_with_its_marks() -> Result<(), String> {
    let (name, phone) = (id::issue(), id::issue());
    let declared = person(name, phone)?.with(id::issue(), Sensitivity::NotSensitive).map_err(shown)?;
    let (_shelf, version) = Shelf::<Agent>::of(id::issue()).declared("agent", declared.clone()).map_err(shown)?;
    let back = common::read::<Agent>(Class::Agent.number(), version.name(), version.version(), &version.encoded()).map_err(shown)?;
    if *back.body() == declared && back.body().mark(name) == Some(Sensitivity::Sensitive) { Ok(()) } else { Err(format!("read back {:?}", back.body())) }
}

#[test]
fn deterministic_agent_the_same_facts_declared_in_any_order_are_written_as_the_same_body() -> Result<(), String> {
    let (name, phone) = (id::issue(), id::issue());
    let one = person(name, phone)?;
    let other = Agent::new(STATE, "active", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?.with(phone, Sensitivity::Sensitive).map_err(shown)?.with(name, Sensitivity::Sensitive).map_err(shown)?;
    let (_a, left) = Shelf::<Agent>::of(id::issue()).declared("agent", one).map_err(shown)?;
    let (_b, right) = Shelf::<Agent>::of(id::issue()).declared("agent", other).map_err(shown)?;
    if left.encoded() == right.encoded() { Ok(()) } else { Err(format!("{:?} against {:?}", left.encoded(), right.encoded())) }
}

#[test]
fn correct_agent_a_body_read_as_another_class_is_refused_jg1202_and_a_cut_body_jg1200() -> Result<(), String> {
    let (_shelf, version) = Shelf::<Agent>::of(id::issue()).declared("agent", person(id::issue(), id::issue())?).map_err(shown)?;
    let body = version.encoded();
    let cut = body.get(..body.len().saturating_sub(3)).ok_or("a body cut at a boundary")?;
    let results = (
        common::read::<unit::records::Entity>(Class::Agent.number(), "agent", 1, &body).map(|_read| ()),
        common::read::<Agent>(Class::Agent.number(), "agent", 1, cut).map(|_read| ()),
    );
    if results == (Err(Refusal::ClassMismatch), Err(Refusal::Unit(base::refusal::Refusal::BodyMalformed))) { Ok(()) } else { Err(format!("got {results:?}")) }
}

#[test]
fn compatible_agent_class_numbers_of_the_four_older_kinds_are_as_they_were() -> Result<(), String> {
    let numbers = (Class::Entity.number(), Class::Membership.number(), Class::Operation.number(), Class::Transaction.number(), Class::Agent.number());
    if numbers == (1, 2, 3, 4, 5) { Ok(()) } else { Err(format!("got {numbers:?}")) }
}

fn adult(age: Uuid) -> Result<Rule, String> {
    Rule::declared(
        Operand::Fact { holder: Holder::Unit, attribute: age, fact_type: FactType::Number },
        Operator::GreaterThanOrEqual,
        Operand::Constant(Value::fact(FactValue::number(18))),
    )
    .map_err(shown)
}

fn judged(kind: &Agent, age: Uuid, years: i64) -> Result<Result<(), Refusal>, String> {
    let facts = vec![Fact::of(age, FactValue::number(years))];
    let context = Context::of(id::issue(), &facts, Member::Absent, 1_000_000).map_err(shown)?;
    Ok(kind.judged(&context))
}

#[test]
fn enforced_agent_a_rule_over_its_facts_is_judged_by_the_operators_whoever_the_actor_is() -> Result<(), String> {
    let age = id::issue();
    let kind = Agent::new(id::issue(), "active", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?.with(age, Sensitivity::Sensitive).map_err(shown)?.ruled(adult(age)?).map_err(shown)?;
    let results = (judged(&kind, age, 30)?, judged(&kind, age, 17)?);
    let expected = (Ok(()), Err(Refusal::Operator(OperatorRefusal::MustBeGreaterOrEqual)));
    if results == expected { Ok(()) } else { Err(format!("got {results:?}")) }
}

#[test]
fn correct_agent_a_rule_over_a_fact_the_kind_does_not_describe_is_refused_jg1205_and_one_declared_twice_jg1239() -> Result<(), String> {
    let age = id::issue();
    let described = Agent::new(id::issue(), "active", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?.with(age, Sensitivity::Sensitive).map_err(shown)?;
    let results = (
        Agent::new(id::issue(), "active", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?.ruled(adult(age)?).map(|_kind| ()),
        described.clone().ruled(adult(age)?).and_then(|kind| kind.ruled(adult(age).map_err(|_failure| Refusal::BodyMalformed)?)).map(|_kind| ()),
    );
    if results == (Err(Refusal::AttributeNotInKind), Err(Refusal::RuleRepeated)) { Ok(()) } else { Err(format!("got {results:?}")) }
}

#[test]
fn ssot_agent_the_rules_read_back_are_the_declared_ones_and_a_kind_with_none_is_written_as_it_was() -> Result<(), String> {
    let age = id::issue();
    let plain = Agent::new(id::issue(), "active", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?.with(age, Sensitivity::Sensitive).map_err(shown)?;
    let ruled = plain.clone().ruled(adult(age)?).map_err(shown)?;
    let (_shelf, with) = Shelf::<Agent>::of(id::issue()).declared("agent", ruled.clone()).map_err(shown)?;
    let (_shelf, without) = Shelf::<Agent>::of(id::issue()).declared("agent", plain).map_err(shown)?;
    let back = common::read::<Agent>(Class::Agent.number(), "agent", 1, &with.encoded()).map_err(shown)?;
    // Both bodies end in their rules' count, which `Rules::put` always writes as eight bytes: the byte before that count is where
    // the two bodies part, so every byte before it is shared and the ruled body is the longer.
    let before_count = without.encoded().len() - 8;
    if *back.body() == ruled && without.encoded().starts_with(&1_i64.to_be_bytes()) && with.encoded().len() > without.encoded().len() && with.encoded().get(..before_count) == without.encoded().get(..before_count) { Ok(()) } else { Err(format!("got {:?}", with.encoded())) }
}
