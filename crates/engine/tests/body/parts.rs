//! The parts of a developer's signed body beyond the first lane's (ADR 0004, ADR 0005 section 5; founder, 2026-11-25: "yes. do it"): the
//! declarations an act makes (a fact attribute with its limits, a measure), a kind version it declares, the nodes it begins, and the
//! refusal of a body that declares and acts at once. A stored written command applied with ids too few or too many for its body is
//! refused with its own code (JG693, JG694). No assert macro (clippy.toml): each check returns `Result<(), Failure>`. Every check runs
//! against a Postgres 17.11 that `DATABASE_URL` names; each makes a database of its own.

use action::operation::Operation;
use crate::common::{RecordedWorld as _, run};
use engine::command::Sent;
use engine::outcome::Outcome;
use engine::recorded::Record;
use engine::refusal::Refusal;
use fixture::outcome::applied;
use serde_json::{Value, json};
use support::failure::Failure;
use crate::scene::{Body, Scene, signed};

/// The code a refusal of the body shows when it declares and acts at once.
const DECLARES_AND_ACTS: &str = "JG1702";

/// A fact attribute declared as a text of any value up to forty characters, not required, as a body names it.
fn text_declaration(attribute: base::id::Uuid) -> Value {
    json!({"fact": {"attribute": attribute.to_string(), "required": false, "limits": {"type": "text", "shortest": 1, "longest": 40, "format": ["letter", "space"], "choices": "any"}}})
}

#[test]
fn correct_a_body_declares_a_fact_and_a_measure_and_the_act_replays() -> Result<(), Failure> {
    run(async {
        let scene = Scene::built().await?;
        let body = Body::new().part("declarations", json!([text_declaration(base::id::issue()), {"measure": base::id::issue().to_string()}])).text()?;
        let outcome = applied(scene.writer.apply(signed(&scene.world, &body, &Operation::Declare)?).await, "the declarations a body makes")?;
        let record = Record::read(&scene.lane.walls, &scene.writer).await?;
        let act = record.acts().last().ok_or_else(|| Failure::missing("act", "the record"))?;
        if act.id() != outcome.transaction() {
            return Err(Failure::unequal("the last act, the one the body made", &outcome.transaction(), &act.id()));
        }
        let other = scene.lane.sharing().await?;
        let found = record.check(&other.walls).await?;
        if found.is_empty() { Ok(()) } else { Err(Failure::unequal("a wall with a declaring body, run again", &"no difference", &found)) }
    })
}

#[test]
fn correct_a_start_a_fact_stated_and_taken_back_are_applied_by_bodies_and_replay() -> Result<(), Failure> {
    run(async {
        let scene = Scene::built().await?;
        let starting = Body::new().starts(json!([scene.start()])).text()?;
        let outcome = applied(scene.writer.apply(signed(&scene.world, &starting, &Operation::Start)?).await, "the start a body asks")?;
        let started = outcome.versions().first().map(record::state::VersionRow::unit).ok_or_else(|| Failure::missing("version the start made", &outcome))?;
        for (stance, operation, what) in [("assert", Operation::State, "the fact a body states"), ("retract", Operation::Retract, "the fact a body takes back")] {
            let change = Body::new().changes(json!([scene.change(started, "renamed", stance)])).text()?;
            let _done = applied(scene.writer.apply(signed(&scene.world, &change, &operation)?).await, what)?;
        }
        let other = scene.lane.sharing().await?;
        let found = Record::read(&scene.lane.walls, &scene.writer).await?.check(&other.walls).await?;
        if found.is_empty() { Ok(()) } else { Err(Failure::unequal("a wall of body-signed acts, run again", &"no difference", &found)) }
    })
}

#[test]
fn enforced_a_fact_declaration_that_breaks_the_limits_of_its_type_is_refused_with_the_declaration_code() -> Result<(), Failure> {
    run(async {
        let scene = Scene::built().await?;
        // A text whose shortest length is above its longest: the declaration unit's own refusal, whole.
        let reversed = json!({"fact": {"attribute": base::id::issue().to_string(), "required": false, "limits": {"type": "text", "shortest": 9_i32, "longest": 2_i32, "format": ["letter"], "choices": "any"}}});
        let body = Body::new().part("declarations", json!([reversed])).text()?;
        match scene.writer.apply(signed(&scene.world, &body, &Operation::Declare)?).await {
            Err(Refusal::Declaration(refusal)) if refusal.code() == "JG074" => Ok(()),
            other => Err(Failure::unequal("the refusal of a reversed limit", "JG074", &other)),
        }
    })
}

#[test]
fn enforced_a_body_that_declares_and_acts_at_once_is_refused_before_anything_is_written() -> Result<(), Failure> {
    run(async {
        let scene = Scene::built().await?;
        let before = Record::read(&scene.lane.walls, &scene.writer).await?.acts().len();
        let body = Body::new().part("declarations", json!([{"measure": base::id::issue().to_string()}])).transfers(json!([scene.transfer(1)])).text()?;
        match scene.writer.apply(signed(&scene.world, &body, &Operation::Declare)?).await {
            Err(Refusal::Body(refusal)) if refusal.code() == DECLARES_AND_ACTS => {}
            other => return Err(Failure::unequal("the refusal of a body that declares and moves", DECLARES_AND_ACTS, &other)),
        }
        let after = Record::read(&scene.lane.walls, &scene.writer).await?.acts().len();
        if before == after { Ok(()) } else { Err(Failure::unequal("the count of acts after a refused body", &before, &after)) }
    })
}

#[test]
fn correct_a_kind_version_a_body_declares_is_held_to_the_carried_checks_of_its_attributes() -> Result<(), Failure> {
    run(async {
        let scene = Scene::built().await?;
        // A kind that names attributes its act does not declare: JG056, the carried version's own check, through the body.
        let kind = scene.world.kind_of(crate::common::World::sides(true, false))?;
        let part = json!({"class": kind.class().number(), "name": kind.name(), "version": kind.version(), "body": kind.encoded()});
        let body = Body::new().part("kinds_declared", json!([part])).text()?;
        match scene.writer.apply(signed(&scene.world, &body, &Operation::Declare)?).await {
            Err(Refusal::Carry(cause)) if cause.code() == "JG056" => Ok(()),
            other => Err(Failure::unequal("the refusal of a kind naming an attribute no declaration stands for", "JG056", &other)),
        }
    })
}

#[test]
fn correct_a_node_a_body_begins_is_read_whole_and_judged_by_the_wall_that_holds_no_such_kind() -> Result<(), Failure> {
    run(async {
        let scene = Scene::built().await?;
        let begun = json!({"first": {"unit": scene.unit.unit.to_string()}, "others": [], "facts": [], "kind": {"name": "a node kind nobody declared", "version": 1_i32}});
        let body = Body::new().part("nodes_begun", json!([begun])).text()?;
        match scene.writer.apply(signed(&scene.world, &body, &Operation::Join)?).await {
            // The body was read whole: it is not the body's shape, and the wall judged the node it begins.
            Err(Refusal::Body(refusal)) => Err(Failure::from(refusal).within("a node body, refused as no body")),
            Ok(Outcome::Applied(done)) => Err(Failure::unequal("a node of a kind the wall does not hold", &"a refusal", &done)),
            Ok(Outcome::Unproven(refusal)) => Err(Failure::unequal("a signed node body", &"proven", &refusal)),
            Ok(Outcome::Refused(_) | Outcome::Repeated(_)) | Err(_) => Ok(()),
        }
    })
}

/// The stored bytes of the last act of the wall, rewritten by `rewritten`, read back as the written command they are and applied again to
/// the writer: the answer is what the parse with those stored ids comes to.
async fn applied_again(scene: &Scene, rewritten: impl FnOnce(&[u8]) -> Result<Vec<u8>, Failure>) -> Result<Result<Outcome, Refusal>, Failure> {
    let record = Record::read(&scene.lane.walls, &scene.writer).await?;
    let act = record.acts().last().ok_or_else(|| Failure::missing("act", "the record"))?;
    let held = act.stored().map_err(Refusal::from)?;
    let sent = Sent::decode(&rewritten(held)?)?;
    Ok(scene.writer.apply(sent).await)
}

/// The place `length` bytes from the end of `held`, as an index.
fn from_end(held: &[u8], length: usize) -> Result<usize, Failure> {
    held.len().checked_sub(length).ok_or_else(|| Failure::overflow("the stored command's length less its ids"))
}

#[test]
fn enforced_a_stored_body_with_fewer_ids_than_its_parse_asks_for_is_refused_jg693() -> Result<(), Failure> {
    run(async {
        let scene = Scene::built().await?;
        let body = Body::new().starts(json!([scene.start()])).text()?;
        let _applied = applied(scene.writer.apply(signed(&scene.world, &body, &Operation::Start)?).await, "the start a body asks")?;
        // The row stores two ids, the transaction and the unit: the count is cut to one and the unit's id taken away.
        let answer = applied_again(&scene, |held| {
            let (counted, transaction) = (from_end(held, 8 + 32)?, from_end(held, 32)?);
            let kept = held.get(..counted).ok_or_else(|| Failure::missing("bytes before the ids", held))?;
            let id = held.get(transaction..).and_then(|rest| rest.get(..16)).ok_or_else(|| Failure::missing("transaction id", held))?;
            Ok(kept.iter().copied().chain(1_usize.to_be_bytes()).chain(id.iter().copied()).collect())
        })
        .await?;
        match answer {
            Err(Refusal::Recorded(fault)) if fault.code() == "JG693" => Ok(()),
            other => Err(Failure::unequal("the refusal of a row with too few ids", "JG693", &other)),
        }
    })
}

#[test]
fn enforced_a_stored_body_with_ids_its_parse_does_not_ask_for_is_refused_jg694() -> Result<(), Failure> {
    run(async {
        let scene = Scene::built().await?;
        let body = Body::new().transfers(json!([scene.transfer(100)])).text()?;
        let _applied = applied(scene.writer.apply(signed(&scene.world, &body, &Operation::Move)?).await, "the act a transfer body asks")?;
        // The row stores one id: the count is raised to two and a second id added, which the parse never asks for.
        let spare = base::id::issue();
        let answer = applied_again(&scene, |held| {
            let (counted, transaction) = (from_end(held, 8 + 16)?, from_end(held, 16)?);
            let kept = held.get(..counted).ok_or_else(|| Failure::missing("bytes before the ids", held))?;
            let id = held.get(transaction..).ok_or_else(|| Failure::missing("transaction id", held))?;
            Ok(kept.iter().copied().chain(2_usize.to_be_bytes()).chain(id.iter().copied()).chain(spare.as_bytes().iter().copied()).collect())
        })
        .await?;
        match answer {
            Err(Refusal::Recorded(fault)) if fault.code() == "JG694" => Ok(()),
            other => Err(Failure::unequal("the refusal of a row with ids left over", "JG694", &other)),
        }
    })
}

#[test]
fn compatible_an_act_stored_in_the_old_form_still_replays_beside_a_body_and_reads_back_whole() -> Result<(), Failure> {
    run(async {
        let scene = Scene::built().await?;
        let body = Body::new().transfers(json!([scene.transfer(10)])).text()?;
        let _applied = applied(scene.writer.apply(signed(&scene.world, &body, &Operation::Move)?).await, "a body beside the old form")?;
        let record = Record::read(&scene.lane.walls, &scene.writer).await?;
        // Every act the scene made in Rust is stored in the old form and reads back as a whole command; the body's reads back written.
        let mut old = 0_usize;
        let mut written = 0_usize;
        for act in record.acts() {
            match Sent::decode(act.stored().map_err(Refusal::from)?)? {
                Sent::Made(_command) => old += 1,
                Sent::Written(_body) => written += 1,
            }
        }
        if old < 6 || written != 1 {
            return Err(Failure::unequal("the old-form acts, at least, and the written ones the record holds", &(6, 1), &(old, written)));
        }
        let other = scene.lane.sharing().await?;
        let found = record.check(&other.walls).await?;
        if found.is_empty() { Ok(()) } else { Err(Failure::unequal("old-form acts and a body, run again", &"no difference", &found)) }
    })
}
