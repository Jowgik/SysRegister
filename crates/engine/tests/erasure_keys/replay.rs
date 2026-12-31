//! A stored command holds its personal values sealed: the determinism check replays it to the same rows and roots (design.md section
//! 9; founder-rulings.md, 2026-11-29: "confirmed"). A typed start and change and a written start each hold a sensitive fact of the
//! `sealed_read` scene, and the record replayed on a second database names no difference.

use crate::common::{applied, run};
use crate::scene::{NOTE, Scene, text};
use action::operation::Operation;
use engine::command::{Unparsed, Written};
use engine::recorded::Record;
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
fn deterministic_a_wall_of_sealed_typed_and_written_acts_replays_with_no_difference() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let (note, _typed) = scene.started("replay-typed-secret-1").await?;
        let _changed = applied(scene.send(scene.states(note, text(scene.secret, "replay-typed-again-2")?)?).await, "the secret is stated again")?;
        let _written = applied(scene.writer.apply(written_start(&scene, "replay-written-secret-3")?).await, "the written start")?;
        let record = Record::read(&scene.lane.walls, &scene.writer).await?;
        let other = scene.lane.sharing().await?;
        let found = record.check(&other.walls).await?;
        if found.is_empty() {
            Ok(())
        } else {
            Err(Failure::unequal("the findings of the replay of sealed typed and written acts", "none", &found))
        }
    })
}

#[test]
fn private_a_written_bodys_command_and_fact_rows_hold_its_secret_sealed() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let secret = "replay-written-row-secret-4a7";
        let got = scene.writer.apply(written_start(&scene, secret)?).await;
        support::note!("erasure_keys: written start: {}", crate::common::said(&got));
        let done = applied(got, "the written start")?;
        let tx = done.transaction();
        let commands_read: Vec<engine::recorded::row::CommandRow<base::mark::Read>> = crate::common::rows(&scene.lane.walls, &scene.writer, engine::recorded::row::CommandColumn::Table).await?;
        let stored_command = commands_read.iter().find(|each| each.tx() == tx).ok_or_else(|| Failure::missing("stored command row of the written start", &tx))?;
        if stored_command.stored().windows(secret.len()).any(|window| window == secret.as_bytes()) {
            return Err(Failure::standing("sensitive value held as plaintext by the stored command row", &[secret]));
        }
        let facts_read: Vec<record::fact::FactRow<base::mark::Read>> = crate::common::rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
        let cipher_row = facts_read.iter().find(|each| each.tx() == tx && each.attribute() == scene.secret).ok_or_else(|| Failure::missing("stored fact row of the written secret", &tx))?;
        let first = cipher_row.value().bytes_or(()).map_err(|()| Failure::unequal("the written fact row's type", &base::fact::FactType::Bytes, &cipher_row.value().fact_type()))?.first();
        if cipher_row.value().fact_type() != base::fact::FactType::Bytes || first != Some(&1_u8) {
            return Err(Failure::unequal("the stored type and first byte of the written secret", &(base::fact::FactType::Bytes, Some(1_u8)), cipher_row.value()));
        }
        Ok(())
    })
}
