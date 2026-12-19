//! The developer's signed JSON body as the stored record of a signed act (ADR 0004, ADR 0005 section 5; founder, 2026-11-25: "yes. do it"):
//! the client signs the hash of the exact bytes of its body (`Written::hash_of`), the writer translates the body once into the command it
//! runs, the row stores the claim, the body and the ids the translation issued, and a replay translates the stored body again with the
//! same ids and makes the same act. Each part of a body is applied and read back; a body changed after signing is refused with its exact
//! code; an act stored in the old form still replays beside it. No assert macro (clippy.toml): each check returns `Result<(), String>`.
//! Every check runs against a Postgres 17.11 that `DATABASE_URL` names; each makes a database of its own.

#[path = "../recorded/common.rs"]
mod common;
mod parts;
mod scene;

use action::operation::Operation;
use common::run;
use engine::command::{Sent, Unparsed, Written};
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use engine::recorded::Record;
use engine::refusal::Refusal;
use fixture::outcome::{applied, shown};
use scene::{Body, Scene, signed};
use serde_json::json;

/// The codes the refusals of a body show.
const NOT_JSON: &str = "JG1700";
const SHAPE_WRONG: &str = "JG1701";
const COMMAND_HASH_MISMATCH: &str = "JG417";

#[test]
fn deterministic_a_transfer_body_applies_is_stored_as_its_body_and_replays_to_the_same_act() -> Result<(), String> {
    run(async {
        let scene = Scene::built().await?;
        let body = Body::new().transfers(json!([scene.transfer(100)])).text()?;
        let outcome = applied(scene.writer.apply(signed(&scene.world, &body, Operation::Move)?).await, "the act a transfer body asks")?;
        let record = Record::read(&scene.lane.walls, &scene.writer).await.map_err(shown)?;
        let act = record.acts().last().ok_or_else(|| String::from("no act"))?;
        if act.id() != outcome.transaction() {
            return Err(String::from("the last act is not the one the body made"));
        }
        let held = act.stored().map_err(|_unkept| String::from("the act holds no command"))?;
        // The row holds the body as signed, whole.
        if !held.windows(body.len()).any(|window| window == body.as_bytes()) {
            return Err(String::from("the stored command does not hold the body's exact bytes"));
        }
        let again = Sent::decode(held).map_err(shown)?;
        if again.issued().first() != Some(&act.id()) {
            return Err(String::from("the first id a body issues is not its act's transaction"));
        }
        // The replay on another database: every stored command run again at its recorded time, the old-form acts and the body's beside each
        // other, makes the rows and roots stored.
        let other = scene.lane.sharing().await?;
        let found = record.check(&other.walls).await.map_err(shown)?;
        if found.is_empty() { Ok(()) } else { Err(format!("a wall with a body-signed act, run again, differs: {found:?}")) }
    })
}

#[test]
fn correct_a_body_changed_after_signing_is_refused_with_the_hash_mismatch_code_and_writes_nothing() -> Result<(), String> {
    run(async {
        let scene = Scene::built().await?;
        let signed_body = Body::new().transfers(json!([scene.transfer(100)])).text()?;
        let sent_body = Body::new().transfers(json!([scene.transfer(101)])).text()?;
        let received = signed(&scene.world, &signed_body, Operation::Move)?.signed().map_err(shown)?;
        let before = Record::read(&scene.lane.walls, &scene.writer).await.map_err(shown)?.acts().len();
        match scene.writer.apply(Unparsed::new(received, sent_body.into_bytes())).await {
            Ok(Outcome::Unproven(refusal)) if refusal.code() == COMMAND_HASH_MISMATCH => {}
            other => return Err(format!("a body changed after signing: want unproven {COMMAND_HASH_MISMATCH}, got {other:?}")),
        }
        let after = Record::read(&scene.lane.walls, &scene.writer).await.map_err(shown)?.acts().len();
        if before == after { Ok(()) } else { Err(format!("a refused body wrote {} acts", after.saturating_sub(before))) }
    })
}

#[test]
fn correct_a_body_that_is_not_json_or_not_the_shape_is_refused_with_its_own_code_after_its_proof() -> Result<(), String> {
    run(async {
        let scene = Scene::built().await?;
        for (body, want) in [("{not json", NOT_JSON), ("{\"reason\":\"x\"}", SHAPE_WRONG)] {
            match scene.writer.apply(signed(&scene.world, body, Operation::Move)?).await {
                Err(Refusal::Body(refusal)) if refusal.code() == want => {}
                other => return Err(format!("the body {body}: want error {want}, got {other:?}")),
            }
        }
        // An unknown field is the shape's refusal too.
        let extra = Body::new().text()?.replacen('{', "{\"extra\":1,", 1);
        match scene.writer.apply(signed(&scene.world, &extra, Operation::Move)?).await {
            Err(Refusal::Body(refusal)) if refusal.code() == SHAPE_WRONG => {}
            other => return Err(format!("an unknown field: want error {SHAPE_WRONG}, got {other:?}")),
        }
        // A body nobody signed is not read for anyone: its claim signs another body, so it is unproven, and says nothing of its parse.
        let other_body = Body::new().transfers(json!([scene.transfer(1)])).text()?;
        let received = signed(&scene.world, &other_body, Operation::Move)?.signed().map_err(shown)?;
        match scene.writer.apply(Unparsed::new(received, b"{not json".to_vec())).await {
            Ok(Outcome::Unproven(refusal)) if refusal.code() == COMMAND_HASH_MISMATCH => Ok(()),
            other => Err(format!("an unsigned garbage body: want unproven {COMMAND_HASH_MISMATCH}, got {other:?}")),
        }
    })
}

#[test]
fn correct_a_start_by_kind_name_and_a_stated_fact_are_applied_and_the_unit_is_the_id_the_engine_issued() -> Result<(), String> {
    run(async {
        let scene = Scene::built().await?;
        let body = Body::new().starts(json!([scene.start()])).text()?;
        let outcome = applied(scene.writer.apply(signed(&scene.world, &body, Operation::Start)?).await, "the start a body asks")?;
        let started = outcome.versions().first().map(record::state::VersionRow::unit).ok_or_else(|| String::from("the start made no version"))?;
        // The record holds the ids the translation issued: the transaction, then the unit it started.
        let record = Record::read(&scene.lane.walls, &scene.writer).await.map_err(shown)?;
        let act = record.acts().last().ok_or_else(|| String::from("no act"))?;
        let stored = Sent::decode(act.stored().map_err(|_unkept| String::from("no command"))?).map_err(shown)?;
        if stored.issued() != [outcome.transaction(), started] {
            return Err(format!("the stored ids are {:?}, want the transaction {} then the unit {started}", stored.issued(), outcome.transaction()));
        }
        // A fact stated of the unit it started, by its id, and taken back.
        let change = Body::new().changes(json!([scene.change(started, "renamed", "assert")])).text()?;
        let _stated = applied(scene.writer.apply(signed(&scene.world, &change, Operation::State)?).await, "the fact a body states")?;
        let take_back = Body::new().changes(json!([scene.change(started, "renamed", "retract")])).text()?;
        let _taken = applied(scene.writer.apply(signed(&scene.world, &take_back, Operation::Retract)?).await, "the fact a body takes back")?;
        // Every one of them replays.
        let other = scene.lane.sharing().await?;
        let found = Record::read(&scene.lane.walls, &scene.writer).await.map_err(shown)?.check(&other.walls).await.map_err(shown)?;
        if found.is_empty() { Ok(()) } else { Err(format!("a wall of body-signed acts, run again, differs: {found:?}")) }
    })
}

#[test]
fn correct_a_start_of_a_kind_the_wall_does_not_hold_is_refused_with_the_kind_code() -> Result<(), String> {
    run(async {
        let scene = Scene::built().await?;
        let body = Body::new().starts(json!([{"kind": "a kind nobody declared", "version": 1, "facts": []}])).text()?;
        match scene.writer.apply(signed(&scene.world, &body, Operation::Start)?).await {
            Err(Refusal::Kind(Rule::UnitOfNoKindInForce)) => Ok(()),
            other => Err(format!("a start of an undeclared kind: want error UnitOfNoKindInForce, got {other:?}")),
        }
    })
}

#[test]
fn deterministic_the_hash_a_claim_signs_for_a_body_is_a_leaf_of_its_exact_bytes_under_its_own_tag() -> Result<(), String> {
    let (one, other) = (Written::hash_of(b"{}").map_err(shown)?, Written::hash_of(b"{} ").map_err(shown)?);
    let again = Written::hash_of(b"{}").map_err(shown)?;
    if one == again && one != other { Ok(()) } else { Err(String::from("a body's hash is not a function of its exact bytes")) }
}
