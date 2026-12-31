//! A repeated refusal's command is stored in a repeat row whose block names its trigger, not a transaction: a signed erasure act
//! naming that repeated command's unit and sensitive fact destroys its key (design.md section 10; ADR 0012; defects row 119).

use crate::common::{World, applied, run};
use crate::scene::Scene;
use action::operation::Operation;
use engine::command::{Unparsed, Written};
use engine::outcome::Outcome;
use serde_json::json;
use support::failure::Failure;

/// A body of the current contract with the one erasure naming `unit` and `facts`, every other part empty.
fn erasure_body(unit: base::id::Uuid, facts: &[base::id::Uuid]) -> Result<String, Failure> {
    let facts: Vec<String> = facts.iter().map(base::id::Uuid::to_string).collect();
    let body = json!({
        "reason": "an erasure act",
        "declarations": [],
        "kinds_declared": [],
        "nodes_begun": [],
        "transfers": [],
        "starts": [],
        "changes": [],
        "reads": [],
        "joins": [],
        "leaves": [],
        "keys_begun": [],
        "keys_ended": [],
        "trigger_facts": [],
        "trigger_under": "generic",
        "action_facts": [],
        "transaction_facts": [],
        "transaction_under": "generic",
        "call": "nothing",
        "erasures": [{"unit": unit.to_string(), "facts": facts, "confirmations": ["I understand the value is destroyed"]}],
    });
    Ok(serde_json::to_string(&body)?)
}

/// The command that carries `body`, signed by the world's origin over the hash of its exact bytes, naming `operation`.
fn signed(world: &World, body: &str, operation: &Operation) -> Result<Unparsed, Failure> {
    let bytes = body.as_bytes().to_vec();
    let received = world.received()?.sign(Written::hash_of(&bytes)?, operation.action()?)?;
    Ok(Unparsed::new(received, bytes))
}

#[test]
fn private_a_repeat_rows_sensitive_copy_is_destroyed_by_a_signed_erasure_act() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let first = scene.starting("forbidden")?;
        let first_unit = first.unit();
        match scene.send(scene.starts(&first)?).await {
            Ok(Outcome::Refused(_)) => {}
            other => return Err(Failure::unequal("the first forbidden start", "a recorded refusal", &other)),
        }
        let second = scene.starting("forbidden")?;
        let second_unit = second.unit();
        match scene.send(scene.starts(&second)?).await {
            Ok(Outcome::Repeated(_)) => {}
            other => return Err(Failure::unequal("the second forbidden start", "a repeat row", &other)),
        }
        let before = scene.lane.keys.owned(scene.writer.wall(), second_unit, scene.secret).await?;
        if before.is_empty() {
            return Err(Failure::unequal("keys of the repeated command before its erasure", "at least one", &before));
        }
        let body = erasure_body(second_unit, &[scene.secret])?;
        let _erased = applied(scene.writer.apply(signed(&scene.world, &body, &Operation::Erase)?).await, "the erasure body asks")?;
        let after = scene.lane.keys.owned(scene.writer.wall(), second_unit, scene.secret).await?;
        if !after.is_empty() {
            return Err(Failure::unequal("the repeated command's keys after the erasure", "none", &after));
        }
        let untouched = scene.lane.keys.owned(scene.writer.wall(), first_unit, scene.secret).await?;
        if untouched.is_empty() {
            return Err(Failure::unequal("keys of the first refused act, which the erasure did not name", "at least one", &untouched));
        }
        Ok(())
    })
}
