//! The kinds readback's API and readback fields: each fact's required and unique marks, the rule in the file's form, and an
//! operation step's file name and fields (report gaps).

use crate::setup::{Ask, NOTE, QUICK, Scene};
use contract::wire::Asked;
use serde_json::{Value, json};
use support::failure::Failure;

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, Failure> {
    value.get(name).ok_or_else(|| Failure::missing("field", value).within(name))
}

fn list<'a>(value: &'a Value, name: &str) -> Result<&'a Vec<Value>, Failure> {
    field(value, name)?.as_array().ok_or_else(|| Failure::missing("list", value).within(name))
}

fn named<'a>(answer: &'a Value, name: &str) -> Result<&'a Value, Failure> {
    list(answer, "kinds")?.iter().find(|kind| kind.get("name").and_then(Value::as_str) == Some(name)).ok_or_else(|| Failure::missing("kind", answer).within(name))
}

#[test]
fn correct_facts_carry_required_and_unique_rules_carry_their_form_and_steps_carry_their_fields() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let ask = Ask::of(scene.client.wall, "kinds", Asked::Kinds, scene.client.wall)?;
    let answered = scene.client.get(&scene.server, &ask)?;
    let answer = answered.answered("the kinds")?;
    let note = named(answer, NOTE)?;
    for fact in list(note, "facts")? {
        if field(fact, "required")?.as_bool() != Some(false) || !field(fact, "unique")?.is_null() {
            return Err(Failure::unequal("the required and unique marks of a fact with no declaration name and no unique key", &(Some(false), Value::Null), fact));
        }
    }
    let rules = list(field(note, "record")?, "rules")?;
    let rule_form = json!({"left": {"fact": scene.fact.to_string()}, "operator": "not_equal", "right": {"value": {"type": "text", "value": "forbidden"}}});
    match rules.as_slice() {
        [rule] if field(rule, "form")? == &rule_form => {}
        other => return Err(Failure::unequal("the note's rule in the definitions file's form", &rule_form, &other)),
    }
    let expansion = list(field(named(answer, QUICK)?, "operation")?, "expansion")?;
    let step_fields = json!({"unit": "fresh", "kind": NOTE, "facts": [{"fact": scene.fact.to_string(), "parameter": "words"}]});
    match expansion.as_slice() {
        [step] if field(step, "step")?.as_str() == Some("start") && field(step, "fields")? == &step_fields => {}
        other => return Err(Failure::unequal("the quick note's start step name and fields", &step_fields, &other)),
    }
    Ok(())
}
