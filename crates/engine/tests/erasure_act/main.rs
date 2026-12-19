//! The signed erasure act (ADR 0012 step 2, contract 15): a body listing a unit and its sensitive facts is signed as the operation
//! Erase, applied and stored with its exact bytes; a fact no kind in force marks sensitive refuses the act whole, recorded JG814;
//! a later read of an erased value answers erased; replay leaves the key destroyed; and a command of an earlier contract, with no
//! list, keeps its hash and decodes without one. The scene is the sealed_read scene, shared by path, not copied. No assert macro
//! (clippy.toml): each check returns `Result<(), String>`.

#[path = "../sealed_opened/common.rs"]
mod common;
#[path = "../sealed_read/scene.rs"]
mod scene;

use crate::common::{World, applied, run, shown};
use crate::scene::{Scene, text};
use action::operation::Operation;
use base::id::Uuid;
use engine::cause::Cause;
use engine::command::{Command, Sent, Unparsed, Written};
use engine::keys::{Erasure, refusal::EraseRefusal};
use engine::opening::{Reader, SealedRow, ServiceRole};
use engine::outcome::Outcome;
use engine::recorded::Record;
use engine::refusal::Refusal;
use serde_json::json;

/// A body of contract 15 with the one erasure naming `unit` and `facts`, every other part empty.
fn erasure_body(unit: Uuid, facts: &[Uuid]) -> Result<String, String> {
    let facts: Vec<String> = facts.iter().map(Uuid::to_string).collect();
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
        "erasures": [{"unit": unit.to_string(), "facts": facts}],
    });
    serde_json::to_string(&body).map_err(shown)
}

/// A body of a contract before 15, with no erasures list, that starts a note.
fn earlier_body(scene: &Scene) -> Result<String, String> {
    let body = json!({
        "reason": "an earlier contract act",
        "declarations": [],
        "kinds_declared": [],
        "nodes_begun": [],
        "transfers": [],
        "starts": [{
            "kind": crate::scene::NOTE,
            "version": 1,
            "facts": [
                {"attribute": scene.state.to_string(), "value": {"type": "text", "value": "open"}, "stance": "assert"},
                {"attribute": scene.secret.to_string(), "value": {"type": "text", "value": "fine"}, "stance": "assert"},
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
    });
    serde_json::to_string(&body).map_err(shown)
}

/// The command that carries `body`, signed by the world's origin over the hash of its exact bytes, naming `operation`.
fn signed(world: &World, body: &str, operation: Operation) -> Result<Unparsed, String> {
    let bytes = body.as_bytes().to_vec();
    let received = world.received()?.sign(Written::hash_of(&bytes).map_err(shown)?, operation.action().map_err(shown)?).map_err(shown)?;
    Ok(Unparsed::new(received, bytes))
}

/// The service role of the scene's wall: a read signed by the world's own key.
async fn role(scene: &Scene) -> Result<ServiceRole, String> {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(shown)?;
    let now = i64::try_from(since.as_micros()).map_err(shown)?;
    let signed = scene.world.received()?.sign([0; 32], scene.world.action).map_err(shown)?;
    match scene.lane.walls.reader(&scene.writer, &signed, now).await.map_err(shown)? {
        Reader::Service(role) => Ok(role),
        Reader::Ungranted => Err(String::from("a read signed by the wall's own key: want the service role, got ungranted")),
    }
}

/// The fact rows of `unit` as stored.
async fn rows(scene: &Scene, unit: Uuid) -> Result<Vec<SealedRow>, String> {
    Ok(scene.lane.walls.current_facts(&scene.writer, unit).await.map_err(shown)?.iter().map(SealedRow::of).collect())
}

#[test]
fn deterministic_a_signed_erasure_body_is_applied_recorded_and_its_act_is_the_operation_erase() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let (unit, _made) = scene.started("fine").await?;
        let body = erasure_body(unit, &[scene.secret])?;
        let outcome = applied(scene.writer.apply(signed(&scene.world, &body, Operation::Erase)?).await, "the erasure body asks")?;
        let record = Record::read(&scene.lane.walls, &scene.writer).await.map_err(shown)?;
        let act = record.acts().last().ok_or_else(|| String::from("no act"))?;
        if act.id() != outcome.transaction() {
            return Err(String::from("the last act is not the transaction the erasure body made"));
        }
        let stored = act.stored().map_err(|_unkept| String::from("the act holds no command"))?;
        if !stored.windows(body.len()).any(|window| window == body.as_bytes()) {
            return Err(String::from("the stored command does not hold the erasure body's exact bytes"));
        }
        let sent = Sent::decode(stored).map_err(shown)?;
        if sent.issued().first() != Some(&outcome.transaction()) {
            return Err(String::from("the first id the erasure body issued is not its transaction"));
        }
        if sent.signed().map_err(shown)?.claim().action() != Operation::Erase.action().map_err(shown)? {
            return Err(String::from("the recorded erasure act does not claim the action of the operation Erase"));
        }
        Ok(())
    })
}

#[test]
fn enforced_an_erasure_naming_a_fact_no_kind_marks_sensitive_is_refused_jg814_whole_and_destroys_no_key() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let (unit, made) = scene.started("fine").await?;
        let body = erasure_body(unit, &[scene.secret, scene.state])?;
        match scene.writer.apply(signed(&scene.world, &body, Operation::Erase)?).await {
            Ok(Outcome::Refused(done)) if done.cause() == Cause::Erase(EraseRefusal::NotSensitive) && done.cause().code() == "JG814" => {}
            other => return Err(format!("an erasure naming the unmarked state beside the secret: want refused JG814, got {other:?}")),
        }
        // Refused whole: the secret named beside the state keeps its key and still opens.
        let role = role(&scene).await?;
        let revealed = scene.writer.reveal(&role, unit, rows(&scene, unit).await?).await.map_err(shown)?;
        let want = base::fact::FactValue::text("fine").map_err(shown)?;
        match revealed.value(made.transaction(), scene.secret) {
            Some(opened) if *opened == want => Ok(()),
            other => Err(format!("the secret after a refused erasure: want \"fine\" opened, got {other:?}")),
        }
    })
}

#[test]
fn private_a_read_of_a_sensitive_fact_the_signed_erasure_act_names_answers_erased() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let (unit, _made) = scene.started("fine").await?;
        let _again = applied(scene.send(scene.states(unit, text(scene.secret, "second words")?)?).await, "the secret is stated again")?;
        let body = erasure_body(unit, &[scene.secret])?;
        let _erased = applied(scene.writer.apply(signed(&scene.world, &body, Operation::Erase)?).await, "the erasure body asks")?;
        let role = role(&scene).await?;
        match scene.writer.reveal(&role, unit, rows(&scene, unit).await?).await {
            Err(Refusal::ValueErased) => Ok(()),
            other => Err(format!("a read of the erased secret: want ValueErased JG691, got {other:?}")),
        }
    })
}

#[test]
fn deterministic_a_replay_of_a_signed_erasure_act_from_the_record_leaves_the_key_destroyed() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let (unit, _made) = scene.started("fine").await?;
        let body = erasure_body(unit, &[scene.secret])?;
        let erased = applied(scene.writer.apply(signed(&scene.world, &body, Operation::Erase)?).await, "the erasure body asks")?;
        match scene.writer.erase_again(erased.transaction()).await {
            Ok(1) => {}
            other => return Err(format!("a replay of the erasure act from the record: want 1 row's key destroyed, got {other:?}")),
        }
        let role = role(&scene).await?;
        match scene.writer.reveal(&role, unit, rows(&scene, unit).await?).await {
            Err(Refusal::ValueErased) => Ok(()),
            other => Err(format!("the erased secret after replay: want ValueErased JG691, got {other:?}")),
        }
    })
}

#[test]
fn compatibility_a_command_of_an_earlier_contract_keeps_its_hash_and_decodes_with_no_erasure_list() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let (unit, _made) = scene.started("fine").await?;
        let starting = scene.starting("fine")?;
        let old = scene.world.starts(&starting)?;
        let old_hash = old.hash().map_err(shown)?;
        let old_bytes = old.encode().map_err(shown)?;
        let back = Command::decode(&old_bytes).map_err(shown)?;
        if !back.erasures().is_empty() {
            return Err(String::from("a command with no erasure list decoded with one"));
        }
        if back.hash().map_err(shown)? != old_hash || back.encode().map_err(shown)? != old_bytes {
            return Err(String::from("a command of an earlier contract did not decode and hash as it was encoded"));
        }
        // A command with the same transaction and no erasure list hashes as the plain one; with a listed erasure it is contract
        // 15's and hashes otherwise, and round-trips its list.
        let plain = scene.world.command("contract 15 erasure", Vec::new())?;
        let plain_hash = plain.hash().map_err(shown)?;
        let listed = plain.erasing(Erasure::of(unit, scene.secret, []));
        let listed_hash = listed.hash().map_err(shown)?;
        if listed_hash == plain_hash {
            return Err(String::from("a listed erasure hashed as no list"));
        }
        let listed_bytes = listed.encode().map_err(shown)?;
        let listed_back = Command::decode(&listed_bytes).map_err(shown)?;
        if listed_back.erasures().len() != 1 || listed_back.hash().map_err(shown)? != listed_hash || listed_back.encode().map_err(shown)? != listed_bytes {
            return Err(String::from("a listed erasure did not decode and hash as it was encoded"));
        }
        // A body of an earlier contract, with no list field, is accepted.
        let body = earlier_body(&scene)?;
        let _old = applied(scene.writer.apply(signed(&scene.world, &body, Operation::Start)?).await, "an earlier contract body")?;
        Ok(())
    })
}
