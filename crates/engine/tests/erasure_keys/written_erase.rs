//! A written body's sensitive fact is sealed under the fact's own key in its command row and its fact row, so a signed erasure act
//! naming the unit and the fact destroys the one key of both copies (design.md section 10; ADR 0012; row 119).

use crate::common::{applied, run};
use crate::scene::{NOTE, Scene};
use action::operation::Operation;
use engine::command::{Unparsed, Written};
use serde_json::json;
use support::failure::Failure;

/// The signed written body that starts one note open with the secret `secret`.
fn written_start(scene: &Scene, secret: &str) -> Result<Unparsed, Failure> {
    let body = json!({
        "reason": "a written start with a secret",
        "declarations": [],
        "kinds_declared": [],
        "nodes_begun": [],
        "transfers": [],
        "starts": [{
            "kind": NOTE,
            "version": 1_i32,
            "facts": [
                {"attribute": scene.state.to_string(), "value": {"type": "text", "value": "open"}, "stance": "assert"},
                {"attribute": scene.secret.to_string(), "value": {"type": "text", "value": secret}, "stance": "assert"},
            ],
        }],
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
        "erasures": [],
    });
    let bytes = serde_json::to_string(&body)?.into_bytes();
    let received = scene.world.received()?.sign(Written::hash_of(&bytes)?, Operation::Start.action()?)?;
    Ok(Unparsed::new(received, bytes))
}

#[test]
fn private_a_written_bodys_command_and_fact_row_key_is_destroyed_by_a_signed_erasure_act() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let done = applied(scene.writer.apply(written_start(&scene, "written-erasure-secret-8f21c")?).await, "the written start")?;
        let unit = done.versions().first().map(record::state::VersionRow::unit).ok_or_else(|| Failure::missing("version of the written start", &done))?;
        let before = scene.lane.keys.owned(scene.writer.wall(), unit, scene.secret).await?;
        if before.is_empty() {
            return Err(Failure::unequal("keys of the written fact before its erasure", "at least one", &before));
        }
        let body = crate::bodies::erasure_body(unit, &[scene.secret])?;
        let _erased = applied(scene.writer.apply(crate::bodies::signed(&scene.world, &body, &Operation::Erase)?).await, "the erasure body asks")?;
        let after = scene.lane.keys.owned(scene.writer.wall(), unit, scene.secret).await?;
        if after.is_empty() {
            Ok(())
        } else {
            Err(Failure::unequal("keys of the written fact after its erasure", "none", &after))
        }
    })
}
