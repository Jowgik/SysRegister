//! The bytes the engine writes for a kind's rules and a mod's body (ADR 0005 section 4; the SDK's byte check, beside crates/cli/tests/bytes.rs):
//! the rules of an Entity, an Agent, a Membership's nodes and an Operation's guards, written in the engine's stored encoding for rules
//! this test builds through the engine's own constructors, and a Mod's body, which is a class body of its base kind. Each is written to
//! the folder `JOWGIK_BYTES_DIR` names with the inputs it was made from, in the shape the SDK takes them; the SDK's test writes the same
//! and holds its bytes equal. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use base::fact::FactValue;
use base::id::Uuid;
use contract::wire::base64;
use operators::rule::{Filter, Fold, Holder, Operand, Operator, Rule, SpanType};
use operators::span::TimeSpan;
use operators::value::Value;
use serde_json::{Value as Json, json};
use std::path::PathBuf;
use support::failure::Failure;
use unit::access::Access;
use unit::agent::Agent;
use unit::membership::{Count, Direction, Membership};
use unit::mods::Mod;
use unit::operations::{Bound, Operation, ParameterType};
use unit::records::{Entity, Sensitivity, Stateful};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Body, Shelf};

/// The folder the run writes its files to, which sdk/typescript/scripts/test.sh names in the variable.
fn folder() -> Result<PathBuf, Failure> {
    std::env::var("JOWGIK_BYTES_DIR").map(PathBuf::from).map_err(|why| Failure::variable("JOWGIK_BYTES_DIR", why))
}

const fn fixed(n: u128) -> Uuid {
    Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0000 | n)
}

fn body_of<B: Body>(body: &B) -> Vec<u8> {
    let mut out = Vec::new();
    body.put(&mut out);
    out
}

fn fact(holder: Holder, attribute: Uuid, fact_type: base::fact::FactType) -> Operand {
    Operand::Fact { holder, attribute, fact_type }
}

fn number(n: i64) -> Operand {
    Operand::Constant(Value::fact(FactValue::number(n)))
}

fn rule(left: Operand, operator: Operator, right: Operand) -> Result<Rule, Failure> {
    Ok(Rule::declared(left, operator, right).map_err(KindRefusal::from)?)
}

/// A unit kind's rules (over its own facts) and the JSON the SDK takes for each, in the order declared.
fn unit_rules(third: Uuid, other: Uuid, measure: Uuid) -> Result<(Vec<Rule>, Json), Failure> {
    use base::fact::FactType::{Number, Text};
    let at_least_zero = rule(fact(Holder::Unit, third, Number), Operator::GreaterThanOrEqual, number(0))?;
    let rules = vec![
        at_least_zero.clone(),
        rule(fact(Holder::Unit, third, Number), Operator::Between, Operand::Bounds { low: Value::fact(FactValue::number(1)), high: Value::fact(FactValue::number(9)) })?,
        rule(Operand::Present { holder: Holder::Unit, attribute: other }, Operator::Implies, Operand::checking(at_least_zero))?,
        rule(Operand::Span { holder: Holder::Unit, start: third, end: other, span: SpanType::Time }, Operator::Overlaps, Operand::Constant(Value::time_span(TimeSpan::new(10, 20).map_err(KindRefusal::from)?)))?,
        rule(Operand::ActAgent, Operator::Equal, Operand::Identity(Holder::Unit))?,
        rule(Operand::ActTime, Operator::GreaterThan, Operand::Constant(Value::fact(FactValue::time(5)?)))?,
        rule(Operand::Holding { holder: Holder::Unit, measure }, Operator::GreaterThanOrEqual, Operand::Constant(Value::fact(FactValue::amount(0)?)))?,
        rule(fact(Holder::Unit, other, Text), Operator::NotEqual, Operand::Constant(Value::fact(FactValue::text("x")?)))?,
        rule(Operand::Stated(third), Operator::Implies, Operand::Present { holder: Holder::Unit, attribute: other })?,
        rule(Operand::AgentOfEarlier { holder: Holder::Unit, attribute: other }, Operator::Equal, Operand::Constant(Value::id(third).map_err(KindRefusal::from)?))?,
    ];
    let (t, o, m) = (third.to_string(), other.to_string(), measure.to_string());
    let json = json!([
        {"left": {"fact": {"holder": "unit", "attribute": t, "type": "number"}}, "operator": "greater_than_or_equal", "right": {"constant": {"fact": {"type": "number", "number": 0_i64}}}},
        {"left": {"fact": {"holder": "unit", "attribute": t, "type": "number"}}, "operator": "between", "right": {"bounds": {"low": {"fact": {"type": "number", "number": 1_i64}}, "high": {"fact": {"type": "number", "number": 9_i64}}}}},
        {"left": {"present": {"holder": "unit", "attribute": o}}, "operator": "implies", "right": {"check": {"left": {"fact": {"holder": "unit", "attribute": t, "type": "number"}}, "operator": "greater_than_or_equal", "right": {"constant": {"fact": {"type": "number", "number": 0_i64}}}}}},
        {"left": {"span": {"holder": "unit", "start": t, "end": o, "type": "time"}}, "operator": "overlaps", "right": {"constant": {"time_span": {"start": 10_i64, "end": 20_i64}}}},
        {"left": "act_agent", "operator": "equal", "right": {"identity": "unit"}},
        {"left": "act_time", "operator": "greater_than", "right": {"constant": {"fact": {"type": "time", "number": 5_i64}}}},
        {"left": {"holding": {"holder": "unit", "measure": m}}, "operator": "greater_than_or_equal", "right": {"constant": {"fact": {"type": "amount", "number": 0_i64}}}},
        {"left": {"fact": {"holder": "unit", "attribute": o, "type": "text"}}, "operator": "not_equal", "right": {"constant": {"fact": {"type": "text", "text": "x"}}}},
        {"left": {"stated": t}, "operator": "implies", "right": {"present": {"holder": "unit", "attribute": o}}},
        {"left": {"agent_of_earlier": {"holder": "unit", "attribute": o}}, "operator": "equal", "right": {"constant": {"id": t}}},
    ]);
    Ok((rules, json))
}

#[test]
fn the_rules_and_the_mod_are_written_for_the_sdk_to_equal() -> Result<(), Failure> {
    let (state, other, third, measure) = (fixed(0x20), fixed(0x21), fixed(0x22), fixed(0x23));
    let (rules, rules_json) = unit_rules(third, other, measure)?;
    let mut entity = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?.with(third, Sensitivity::Sensitive)?.with(other, Sensitivity::NotSensitive)?.then("open", "closed")?;
    for each in &rules {
        entity = entity.ruled(each.clone())?;
    }
    let mut agent = Agent::new(state, "active", Sensitivity::NotSensitive, Access::Open)?.with(other, Sensitivity::Sensitive)?;
    agent = agent.ruled(rule(fact(Holder::Unit, other, base::fact::FactType::Text), Operator::Equal, Operand::Constant(Value::fact(FactValue::text("a")?)))?)?;
    // Rules over a membership's nodes: a count, a fold, a fact of the node, and the pairwise span of its members.
    let filter = Filter::all().of_kind("x").map_err(KindRefusal::from)?.in_state("open").map_err(KindRefusal::from)?;
    let counted = rule(Operand::Count(filter), Operator::GreaterThanOrEqual, number(1))?;
    let folded = rule(Operand::Fold { function: Fold::Sum, attribute: third, fact_type: base::fact::FactType::Amount, filter: Filter::all() }, Operator::LessThanOrEqual, Operand::Constant(Value::fact(FactValue::amount(100)?)))?;
    let named = rule(fact(Holder::Node, state, base::fact::FactType::Text), Operator::NotEqual, Operand::Constant(Value::fact(FactValue::text("x")?)))?;
    let apart = rule(Operand::Span { holder: Holder::Member, start: third, end: other, span: SpanType::Time }, Operator::Disjoint, Operand::Span { holder: Holder::Peer, start: third, end: other, span: SpanType::Time })?;
    let membership = Membership::stating(state, Sensitivity::NotSensitive, Access::Open, &["open"], &["member"], Direction::Flat)?
        .fact(other, Sensitivity::Sensitive)?
        .fact(third, Sensitivity::NotSensitive)?
        .rule("open", "member", Count::any(), Count::any())?
        .ruled(counted)?
        .ruled(folded)?
        .ruled(named)?
        .ruled(apart)?
        .declared()?;
    // An operation's guards: rules that read the time of the act.
    let numbered: Vec<_> = engine::grant::operations().collect();
    let start = numbered.first().ok_or_else(|| Failure::missing("first operation", &numbered))?.clone();
    let guarded = Operation::declared(&[("label", ParameterType::Fact(base::fact::FactType::Text))], start, vec![Bound::start("made", "Ledger", &[(other, "label")])?], &[(other, Sensitivity::NotSensitive)])?
        .timed(rule(Operand::ActTime, Operator::GreaterThan, Operand::Constant(Value::fact(FactValue::time(7)?)))?)?
        .timed(rule(Operand::ActTime, Operator::LessThan, Operand::Constant(Value::fact(FactValue::time(99)?)))?)?;
    // A mod's body is the body of its base kind's class, tightened: the base has two steps, the mod one.
    let base = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?.then("open", "closed")?.then("open", "held")?;
    let (_shelf, version) = Shelf::<Entity>::of(fixed(0x10)).declared("Ledger", base)?;
    let tighter = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?.then("open", "closed")?;
    let modded = Mod::of(&version, tighter)?;
    let (t, o, s) = (third.to_string(), other.to_string(), state.to_string());
    let written = json!([
        {"class": "entity", "access": "open", "state": s, "first": "open", "mark": "not_sensitive", "attributes": [{"attribute": t, "mark": "sensitive"}, {"attribute": o, "mark": "not_sensitive"}], "steps": [{"from": "open", "to": "closed"}],
         "valued": {"undeclared": true}, "rules": rules_json, "body": base64(&body_of(&entity))},
        {"class": "agent", "access": "open", "state": s, "first": "active", "mark": "not_sensitive", "attributes": [{"attribute": o, "mark": "sensitive"}], "steps": [],
         "rules": [{"left": {"fact": {"holder": "unit", "attribute": o, "type": "text"}}, "operator": "equal", "right": {"constant": {"fact": {"type": "text", "text": "a"}}}}], "body": base64(&body_of(&agent))},
        {"class": "membership", "access": "open", "state": s, "mark": "not_sensitive", "node_states": [{"value": "open"}], "member_states": [{"value": "member"}], "direction": "flat", "pairs": "any", "duplicates": "allowed",
         "attributes": [{"attribute": o, "mark": "sensitive"}, {"attribute": t, "mark": "not_sensitive"}],
         "rules": [{"node_state": "open", "member_state": "member", "per_node": {"low": 0_i64}, "per_member": {"low": 0_i64}}],
         "node_rules": [
            {"left": {"count": {"kind": "x", "state": "open"}}, "operator": "greater_than_or_equal", "right": {"constant": {"fact": {"type": "number", "number": 1_i64}}}},
            {"left": {"fold": {"function": "sum", "attribute": t, "type": "amount", "filter": {}}}, "operator": "less_than_or_equal", "right": {"constant": {"fact": {"type": "amount", "number": 100_i64}}}},
            {"left": {"fact": {"holder": "node", "attribute": s, "type": "text"}}, "operator": "not_equal", "right": {"constant": {"fact": {"type": "text", "text": "x"}}}},
            {"left": {"span": {"holder": "member", "start": t, "end": o, "type": "time"}}, "operator": "disjoint", "right": {"span": {"holder": "peer", "start": t, "end": o, "type": "time"}}}],
         "body": base64(&body_of(&membership))},
        {"class": "operation", "grant": "start", "parameters": [{"name": "label", "fact": "text"}], "steps": [{"start": {"unit": "made", "kind": "Ledger", "facts": [{"attribute": o, "parameter": "label"}]}}],
         "attributes": [{"attribute": o, "mark": "not_sensitive"}],
         "guards": [
            {"left": "act_time", "operator": "greater_than", "right": {"constant": {"fact": {"type": "time", "number": 7_i64}}}},
            {"left": "act_time", "operator": "less_than", "right": {"constant": {"fact": {"type": "time", "number": 99_i64}}}}],
         "body": base64(&body_of(&guarded))},
        {"class": "entity", "access": "open", "state": s, "first": "open", "mark": "not_sensitive", "attributes": [], "steps": [{"from": "open", "to": "closed"}], "valued": {"undeclared": true}, "rules": [], "mod": true, "body": base64(&modded.encoded())},
    ]);
    let file = folder()?.join("rules.json");
    std::fs::write(&file, written.to_string()).map_err(|why| Failure::file(&file, why))
}
