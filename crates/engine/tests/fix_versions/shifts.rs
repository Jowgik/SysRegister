//! Fault 3: `Shifts` for Entity, Agent and Operation, as Membership and Transaction have it: add, tighten, loosen, or none, each read
//! from the bodies, and a mod read against another kind refused `ModKindWrong`.

use unit::records::Stateful;
use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use operators::rule::{Holder, Operand, Operator, Rule};
use operators::value::Value;
use record::value::{Permit, Sides};
use unit::agent::Agent;
use unit::mods::{Mod, Shifts, shift_by};
use unit::operations::{Operation, ParameterType, Bound};
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal;
use unit::shelf::{Body, Shelf, Version};

pub(crate) fn shown<E: std::fmt::Debug>(failure: E) -> String {
    format!("{failure:?}")
}

const STATE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0f01);
const NOTE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0f02);
const OTHER: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0f03);
const GOLD: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0f04);
const SILVER: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0f05);

/// Version 1 of a kind of any class.
pub(crate) fn version<B: Body + Clone>(body: B) -> Result<Version<B>, String> {
    Shelf::<B>::of(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0f10)).declared("kind", body).map(|(_shelf, held)| held).map_err(shown)
}

/// What the mod `body` does to `base`: the kind's own reading of the body, so a body that changes nothing reads `none()` and is
/// still an act's mod for the judge to refuse with `ChangesNothing` (that refusal is `Mod::of`'s for a made mod).
fn shift<B: Shifts + Clone>(base: &Version<B>, body: B) -> Result<std::collections::BTreeSet<unit::mods::Change>, String> {
    Ok(body.shift(base.body()))
}

fn none() -> std::collections::BTreeSet<unit::mods::Change> {
    shift_by([])
}
fn adds() -> std::collections::BTreeSet<unit::mods::Change> {
    shift_by([unit::mods::Change::Adds])
}
fn tightens() -> std::collections::BTreeSet<unit::mods::Change> {
    shift_by([unit::mods::Change::Tightens])
}
fn loosens() -> std::collections::BTreeSet<unit::mods::Change> {
    shift_by([unit::mods::Change::Loosens])
}
fn both() -> std::collections::BTreeSet<unit::mods::Change> {
    shift_by([unit::mods::Change::Tightens, unit::mods::Change::Loosens])
}

fn checked(got: &[(&str, std::collections::BTreeSet<unit::mods::Change>, std::collections::BTreeSet<unit::mods::Change>)]) -> Result<(), String> {
    let wrong: Vec<String> = got.iter().filter(|(_what, found, want)| found != want).map(|(what, found, want)| format!("{what}: {found:?}, want {want:?}")).collect();
    if wrong.is_empty() { Ok(()) } else { Err(wrong.join("; ")) }
}

/// An entity of states open and closed with one step, and a fact of `NOTE`.
fn entity() -> Result<Entity, String> {
    Entity::new(STATE, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|kind| kind.with(NOTE, Sensitivity::NotSensitive)).and_then(|kind| kind.then("open", "closed")).map_err(shown)
}

fn entity_rule() -> Result<Rule, String> {
    Rule::declared(Operand::Fact { holder: Holder::Unit, attribute: NOTE, fact_type: FactType::Amount }, Operator::GreaterThan, Operand::Constant(FactValue::amount(1).map(Value::fact).map_err(shown)?)).map_err(shown)
}

#[test]
fn correct_fault3_a_mod_of_an_entity_kind_adds_tightens_or_loosens_as_its_body_says() -> Result<(), String> {
    let base = version(entity()?)?;
    let sides = |owe: Permit| Sides::declare(owe, Permit::Allowed);
    let valued = version(entity()?.valued(sides(Permit::Refused)).measuring(GOLD).map_err(shown)?)?;
    let both_measures = entity()?.valued(sides(Permit::Refused)).measuring(GOLD).and_then(|kind| kind.measuring(SILVER)).map_err(shown)?;
    let gold_only = entity()?.valued(sides(Permit::Refused)).measuring(GOLD).map_err(shown)?;
    checked(&[
        ("the same", shift(&base, entity()?)?, none()),
        ("a fact added", shift(&base, entity()?.with(OTHER, Sensitivity::NotSensitive).map_err(shown)?)?, adds()),
        ("a fact dropped", shift(&base, Entity::new(STATE, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|kind| kind.then("open", "closed")).map_err(shown)?)?, tightens()),
        ("a fact marked sensitive", shift(&base, Entity::new(STATE, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|kind| kind.with(NOTE, Sensitivity::Sensitive)).and_then(|kind| kind.then("open", "closed")).map_err(shown)?)?, both()),
        ("a step between named states", shift(&base, entity()?.then("closed", "open").map_err(shown)?)?, loosens()),
        ("a step to a state the kind lacks", shift(&base, entity()?.then("open", "held").map_err(shown)?)?, adds()),
        ("a step dropped", shift(&base, Entity::new(STATE, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|kind| kind.with(NOTE, Sensitivity::NotSensitive)).map_err(shown)?)?, tightens()),
        ("the first state turned", shift(&base, Entity::new(STATE, "closed", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|kind| kind.with(NOTE, Sensitivity::NotSensitive)).and_then(|kind| kind.then("closed", "open")).map_err(shown)?)?, both()),
        ("a rule added", shift(&base, entity()?.ruled(entity_rule()?).map_err(shown)?)?, tightens()),
        ("a rule dropped", shift(&version(entity()?.ruled(entity_rule()?).map_err(shown)?)?, entity()?)?, loosens()),
        ("measures declared, with a side a bare entity refuses", shift(&base, gold_only.clone())?, shift_by([unit::mods::Change::Adds, unit::mods::Change::Loosens])),
        ("a measure added", shift(&valued, both_measures)?, adds()),
        ("measures dropped", shift(&valued, entity()?)?, tightens()),
        ("a side allowed", shift(&valued, entity()?.valued(sides(Permit::Allowed)).measuring(GOLD).map_err(shown)?)?, loosens()),
        ("a side refused", shift(&version(entity()?.valued(sides(Permit::Allowed)).measuring(GOLD).map_err(shown)?)?, gold_only)?, tightens()),
    ])
}

fn agent() -> Result<Agent, String> {
    Agent::new(STATE, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|kind| kind.with(NOTE, Sensitivity::NotSensitive)).and_then(|kind| kind.then("open", "closed")).map_err(shown)
}

#[test]
fn correct_fault3_a_mod_of_an_agent_kind_adds_tightens_or_loosens_as_its_body_says() -> Result<(), String> {
    let base = version(agent()?)?;
    let bare = Agent::new(STATE, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|kind| kind.then("open", "closed")).map_err(shown)?;
    checked(&[
        ("the same", shift(&base, agent()?)?, none()),
        ("a fact added", shift(&base, agent()?.with(OTHER, Sensitivity::Sensitive).map_err(shown)?)?, adds()),
        ("a fact dropped", shift(&base, bare)?, tightens()),
        ("a step between named states", shift(&base, agent()?.then("closed", "open").map_err(shown)?)?, loosens()),
        ("a step to a state the kind lacks", shift(&base, agent()?.then("closed", "gone").map_err(shown)?)?, adds()),
    ])
}

/// An operation of one amount parameter that states it: a Start makes a unit of the kind `account` with the parameter as the fact of
/// `NOTE`, a State states the parameter on the unit parameter `target`, an existing unit of that kind.
fn operation(parameters: &[(&str, FactType)], grant: Primitive, steps: &[(Primitive, &str)]) -> Result<Operation, String> {
    let steps = steps
        .iter()
        .map(|(primitive, name)| if *primitive == Primitive::Start { Bound::start("unit", "account", &[(NOTE, name)]) } else { Bound::state("target", &[(NOTE, name)]) })
        .collect::<Result<Vec<_>, _>>()
        .map_err(shown)?;
    let mut typed: Vec<(&str, ParameterType)> = parameters.iter().map(|(name, fact_type)| (*name, ParameterType::Fact(fact_type.clone()))).collect();
    typed.push(("target", ParameterType::Unit(String::from("account"))));
    Operation::declared(&typed, grant, steps, &[]).map_err(shown)
}

#[test]
fn correct_fault3_a_mod_of_an_operation_kind_adds_tightens_or_loosens_as_its_body_says() -> Result<(), String> {
    let amount = [("amount", FactType::Amount)];
    let base = version(operation(&amount, Primitive::State, &[(Primitive::State, "amount")])?)?;
    let two = [("amount", FactType::Amount), ("note", FactType::Text)];
    let guard = Rule::declared(Operand::ActTime, Operator::LessThan, Operand::Constant(FactValue::time(5).map(Value::fact).map_err(shown)?)).map_err(shown)?;
    let guarded = operation(&amount, Primitive::State, &[(Primitive::State, "amount")])?.timed(guard).map_err(shown)?;
    checked(&[
        ("the same", shift(&base, operation(&amount, Primitive::State, &[(Primitive::State, "amount")])?)?, none()),
        ("a parameter added", shift(&base, operation(&two, Primitive::State, &[(Primitive::State, "amount"), (Primitive::Start, "note")])?)?, shift_by([unit::mods::Change::Adds, unit::mods::Change::Tightens])),
        ("a parameter dropped", shift(&version(operation(&two, Primitive::State, &[(Primitive::State, "amount"), (Primitive::Start, "note")])?)?, operation(&amount, Primitive::State, &[(Primitive::State, "amount")])?)?, shift_by([unit::mods::Change::Tightens, unit::mods::Change::Loosens])),
        ("a parameter retyped", shift(&base, operation(&[("amount", FactType::Number)], Primitive::State, &[(Primitive::State, "amount")])?)?, both()),
        ("another grant", shift(&version(operation(&two, Primitive::State, &[(Primitive::State, "amount"), (Primitive::Start, "note")])?)?, operation(&two, Primitive::Start, &[(Primitive::State, "amount"), (Primitive::Start, "note")])?)?, both()),
        ("a time guard added", shift(&base, guarded.clone())?, tightens()),
        ("a time guard dropped", shift(&version(guarded)?, operation(&amount, Primitive::State, &[(Primitive::State, "amount")])?)?, loosens()),
    ])
}

#[test]
fn enforced_fault3_a_mod_read_against_another_kind_or_version_of_its_class_is_refused_jg1249() -> Result<(), String> {
    let base = version(entity()?)?;
    let made = Mod::of(&base, entity()?.with(OTHER, Sensitivity::NotSensitive).map_err(shown)?).map_err(shown)?;
    let other = Shelf::<Entity>::of(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0f10)).declared("another", entity()?).map(|(_shelf, held)| held).map_err(shown)?;
    let against = (made.shift(&base), made.shift(&other).map(|_shift| ()));
    if against == (Ok(adds()), Err(Refusal::ModKindWrong)) { Ok(()) } else { Err(format!("got {against:?}")) }
}
