//! The scene the routes are asked of, read back through the front's earlier routes (the outcome of a transaction, the facts of a unit)
//! before any new route is asked of it: what the other modules assume about it is held here once.

use crate::setup::{Ask, Scene};
use base::id::Uuid;
use contract::wire::Asked;
use serde_json::Value;
use std::collections::BTreeMap;
use support::failure::Failure;

/// Each act of the scene is applied: its outcome, as the record holds it, says so.
#[test]
fn correct_every_act_of_the_scene_is_applied_as_the_record_holds_it() -> Result<(), Failure> {
    let scene = Scene::built()?;
    for transaction in scene.acts.iter().chain(&scene.declared) {
        let ask = Ask::of(scene.client.wall, &format!("outcomes/{transaction}"), Asked::Outcome, *transaction)?;
        let outcome = scene.client.get(&scene.server, &ask)?;
        if outcome.answered("an outcome of the scene")?.get("outcome").and_then(Value::as_str) != Some("applied") {
            return Err(Failure::unequal("the outcome of an act of the scene", "applied", &outcome).within(transaction));
        }
    }
    Ok(())
}

/// The (attribute, transaction) pairs of the facts a unit holds now.
fn held(scene: &Scene, unit: Uuid) -> Result<BTreeMap<String, String>, Failure> {
    let facts = scene.client.facts(&scene.server, unit)?;
    let listed = facts.answered("the facts of a unit")?.get("facts").and_then(Value::as_array).ok_or_else(|| Failure::missing("facts", &facts))?;
    listed
        .iter()
        .map(|fact| {
            let text = |name: &'static str| fact.get(name).and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing(name, fact));
            Ok((text("attribute")?, text("transaction")?))
        })
        .collect()
}

/// The note holds its state from the act that closed it and its words from the act that stated them again; the later note holds both from
/// the act that started it.
#[test]
fn correct_the_notes_hold_the_facts_the_acts_of_the_scene_stated() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let [began, closed, stated] = scene.acts;
    let pairs = |state: Uuid, fact: Uuid| BTreeMap::from([(scene.state.to_string(), state.to_string()), (scene.fact.to_string(), fact.to_string())]);
    let (note, later) = (held(&scene, scene.note)?, held(&scene, scene.later)?);
    if note != pairs(closed, stated) || later != pairs(began, began) {
        return Err(Failure::unequal("the facts of the two notes", &(pairs(closed, stated), pairs(began, began)), &(note, later)));
    }
    Ok(())
}
