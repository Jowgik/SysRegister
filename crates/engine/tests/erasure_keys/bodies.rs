//! Bodies signed by a world's origin, shared by the erasure checks of this folder that ask through a written act.

use crate::common::World;
use action::operation::Operation;
use engine::command::{Unparsed, Written};
use serde_json::json;
use support::failure::Failure;

/// A body of the current contract with the one erasure naming `unit` and `facts`, every other part empty.
pub(crate) fn erasure_body(unit: base::id::Uuid, facts: &[base::id::Uuid]) -> Result<String, Failure> {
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
pub(crate) fn signed(world: &World, body: &str, operation: &Operation) -> Result<Unparsed, Failure> {
    let bytes = body.as_bytes().to_vec();
    let received = world.received()?.sign(Written::hash_of(&bytes)?, operation.action()?)?;
    Ok(Unparsed::new(received, bytes))
}
