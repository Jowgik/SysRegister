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
use support::failure::Failure;

mod common;

/// The attribute every agent kind of these tests states its state by.
const STATE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0a01);

fn person(name: Uuid, phone: Uuid) -> Result<Agent, Refusal> {
    Agent::new(STATE, "active", Sensitivity::NotSensitive, unit::access::Access::Open)?.with(name, Sensitivity::Sensitive)?.with(phone, Sensitivity::Sensitive)
}

#[test]
fn correct_agent_is_declared_with_its_facts_and_refuses_a_fact_stated_twice_jg1204() -> Result<(), Failure> {
    let (name, phone) = (id::issue(), id::issue());
    let kind = person(name, phone)?;
    let twice = kind.clone().with(name, Sensitivity::NotSensitive).err();
    let declared = Shelf::<Agent>::of(id::issue()).declared("agent", kind).map(|(_shelf, version)| version.version())?;
    if declared == 1 && twice == Some(Refusal::AttributeRepeated) { Ok(()) } else { Err(Failure::unequal("the version declared and a fact stated twice", &(1, Refusal::AttributeRepeated), &(declared, twice))) }
}

#[test]
fn correct_agent_a_fact_the_kind_does_not_describe_is_refused_jg1205() -> Result<(), Failure> {
    let (name, phone) = (id::issue(), id::issue());
    let kind = person(name, phone)?;
    let stated = FactValue::text("Rahim")?;
    let results = (kind.describes(BTreeMap::from([(name, stated.clone())]).keys()), kind.describes(BTreeMap::from([(id::issue(), stated)]).keys()));
    if results == (Ok(()), Err(Refusal::AttributeNotInKind)) { Ok(()) } else { Err(Failure::unequal("a described fact held, an undescribed refused", &Refusal::AttributeNotInKind, &results)) }
}

#[test]
fn ssot_agent_the_kind_read_back_is_the_declared_one_with_its_marks() -> Result<(), Failure> {
    let (name, phone) = (id::issue(), id::issue());
    let declared = person(name, phone)?.with(id::issue(), Sensitivity::NotSensitive)?;
    let (_shelf, version) = Shelf::<Agent>::of(id::issue()).declared("agent", declared.clone())?;
    let back = common::read::<Agent>(Class::Agent.number(), version.name(), version.version(), &version.encoded())?;
    if *back.body() == declared && back.body().mark(name) == Some(Sensitivity::Sensitive) { Ok(()) } else { Err(Failure::unequal("the kind read back with its marks", &declared, back.body())) }
}

#[test]
fn deterministic_agent_the_same_facts_declared_in_any_order_are_written_as_the_same_body() -> Result<(), Failure> {
    let (name, phone) = (id::issue(), id::issue());
    let one = person(name, phone)?;
    let other = Agent::new(STATE, "active", Sensitivity::NotSensitive, unit::access::Access::Open)?.with(phone, Sensitivity::Sensitive)?.with(name, Sensitivity::Sensitive)?;
    let (_a, left) = Shelf::<Agent>::of(id::issue()).declared("agent", one)?;
    let (_b, right) = Shelf::<Agent>::of(id::issue()).declared("agent", other)?;
    if left.encoded() == right.encoded() { Ok(()) } else { Err(Failure::unequal("the same facts declared in two orders", &left.encoded(), &right.encoded())) }
}

#[test]
fn correct_agent_a_body_read_as_another_class_is_refused_jg1202_and_a_cut_body_jg1200() -> Result<(), Failure> {
    let (_shelf, version) = Shelf::<Agent>::of(id::issue()).declared("agent", person(id::issue(), id::issue())?)?;
    let body = version.encoded();
    let cut_at = body.len().checked_sub(3).ok_or_else(|| Failure::missing("three bytes to cut", &body))?;
    let cut = body.get(..cut_at).ok_or_else(|| Failure::missing("body before the cut", &body))?;
    let results = (
        common::read::<unit::records::Entity>(Class::Agent.number(), "agent", 1, &body).map(|_read| ()),
        common::read::<Agent>(Class::Agent.number(), "agent", 1, cut).map(|_read| ()),
    );
    let want = (Err(Refusal::ClassMismatch), Err(Refusal::Unit(base::refusal::Refusal::BodyMalformed)));
    if results == want { Ok(()) } else { Err(Failure::unequal("a body read as another class, and a cut body", &want, &results)) }
}

#[test]
fn compatible_agent_class_numbers_of_the_four_older_kinds_are_as_they_were() -> Result<(), Failure> {
    let numbers = (Class::Entity.number(), Class::Membership.number(), Class::Operation.number(), Class::Transaction.number(), Class::Agent.number());
    if numbers == (1, 2, 3, 4, 5) { Ok(()) } else { Err(Failure::unequal("the class numbers", &(1, 2, 3, 4, 5), &numbers)) }
}

fn adult(age: Uuid) -> Result<Rule, Refusal> {
    Ok(Rule::declared(
        Operand::Fact { holder: Holder::Unit, attribute: age, fact_type: FactType::Number },
        Operator::GreaterThanOrEqual,
        Operand::Constant(Value::fact(FactValue::number(18))),
    )?)
}

fn judged(kind: &Agent, age: Uuid, years: i64) -> Result<Result<(), Refusal>, Refusal> {
    let facts = vec![Fact::of(age, FactValue::number(years))];
    let context = Context::of(id::issue(), &facts, &Member::Absent, 1_000_000)?;
    Ok(kind.judged(&context))
}

#[test]
fn enforced_agent_a_rule_over_its_facts_is_judged_by_the_operators_whoever_the_actor_is() -> Result<(), Failure> {
    let age = id::issue();
    let kind = Agent::new(id::issue(), "active", Sensitivity::NotSensitive, unit::access::Access::Open)?.with(age, Sensitivity::Sensitive)?.ruled(adult(age)?)?;
    let results = (judged(&kind, age, 30)?, judged(&kind, age, 17)?);
    let expected = (Ok(()), Err(Refusal::Operator(OperatorRefusal::MustBeGreaterOrEqual)));
    if results == expected { Ok(()) } else { Err(Failure::unequal("an actor of 30 and one of 17", &expected, &results)) }
}

#[test]
fn correct_agent_a_rule_over_a_fact_the_kind_does_not_describe_is_refused_jg1205_and_one_declared_twice_jg1239() -> Result<(), Failure> {
    let age = id::issue();
    let described = Agent::new(id::issue(), "active", Sensitivity::NotSensitive, unit::access::Access::Open)?.with(age, Sensitivity::Sensitive)?;
    let results = (
        Agent::new(id::issue(), "active", Sensitivity::NotSensitive, unit::access::Access::Open)?.ruled(adult(age)?).map(|_kind| ()),
        described.clone().ruled(adult(age)?).and_then(|kind| kind.ruled(adult(age)?)).map(|_kind| ()),
    );
    let want = (Err(Refusal::AttributeNotInKind), Err(Refusal::RuleRepeated));
    if results == want { Ok(()) } else { Err(Failure::unequal("a rule over an undescribed fact, and one declared twice", &want, &results)) }
}

#[test]
fn ssot_agent_the_rules_read_back_are_the_declared_ones_and_a_kind_with_none_is_written_as_it_was() -> Result<(), Failure> {
    let age = id::issue();
    let plain = Agent::new(id::issue(), "active", Sensitivity::NotSensitive, unit::access::Access::Open)?.with(age, Sensitivity::Sensitive)?;
    let ruled = plain.clone().ruled(adult(age)?)?;
    let (_shelf, with) = Shelf::<Agent>::of(id::issue()).declared("agent", ruled.clone())?;
    let (_shelf, without) = Shelf::<Agent>::of(id::issue()).declared("agent", plain)?;
    let back = common::read::<Agent>(Class::Agent.number(), "agent", 1, &with.encoded())?;
    // Both bodies end in their rules' count, which `Rules::put` always writes as eight bytes: the byte before that count is where
    // the two bodies part, so every byte before it is shared and the ruled body is the longer.
    let before_count = without.encoded().len() - 8;
    if *back.body() == ruled && without.encoded().starts_with(&1_i64.to_be_bytes()) && with.encoded().len() > without.encoded().len() && with.encoded().get(..before_count) == without.encoded().get(..before_count) { Ok(()) } else { Err(Failure::unequal("the ruled body read back, extending the plain one after its count", &without.encoded(), &with.encoded())) }
}
