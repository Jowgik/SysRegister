//! `GET /v1/walls/{wall}/outcomes/{transaction}` read whole (defects.md row 139), and what each act of the acts list called.

use crate::asked::{field, list, request, text, texts};
use crate::setup::{Ask, NOTE, Narrow, QUICK, Scene, body, with};
use action::operation::Operation;
use base::id::Uuid;
use contract::wire::{Asked, bytes};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use test_units::wall::shown;

/// The read of the outcome of `transaction` on `wall`.
fn outcome_of(wall: Uuid, transaction: Uuid) -> Result<Ask, String> {
    Ask::of(wall, &format!("outcomes/{transaction}"), Asked::Outcome, transaction)
}

/// The 32 bytes of the base64 field `name` of `value`.
fn hash(value: &Value, name: &str) -> Result<[u8; 32], String> {
    bytes(text(value, name)?).map_err(shown)?.try_into().map_err(|held: Vec<u8>| format!("{name} holds {} bytes, want 32", held.len()))
}

/// The proof a changed version carries, as the seal reads one.
fn proof(changed: &Value) -> Result<seal::tree::Proof, String> {
    let shown_proof = field(changed, "proof")?;
    let number = |name: &str| field(shown_proof, name)?.as_i64().ok_or_else(|| format!("{name} is no number in {shown_proof}"));
    let path = list(shown_proof, "path")?
        .iter()
        .map(|sibling| bytes(sibling.as_str().ok_or_else(|| format!("{sibling} is no text"))?).map_err(shown)?.try_into().map_err(|held: Vec<u8>| format!("a sibling of {} bytes", held.len())))
        .collect::<Result<Vec<[u8; 32]>, String>>()?;
    seal::tree::Proof::parse(usize::try_from(number("index")?).map_err(shown)?, number("size")?, path).map_err(shown)
}

/// The act that started four units shows each with the proof that leads its leaf to its table's root in the block that seals it, the
/// facts it stated, the kind version it ran under, the operation it called and the open grant it used.
#[test]
fn correct_an_outcome_shows_the_records_changed_with_proofs_that_hold() -> Result<(), String> {
    let scene = Scene::built()?;
    let [began, _closed, _stated] = scene.acts;
    let read = scene.client.get(&scene.server, &outcome_of(scene.client.wall, began)?)?;
    let answer = read.answered("the outcome of the starts")?;
    let units: BTreeSet<String> = texts(list(answer, "changed")?, "unit")?.into_iter().collect();
    let want: BTreeSet<String> = [scene.note, scene.later, scene.first, scene.second].iter().map(Uuid::to_string).collect();
    if units != want {
        return Err(format!("the records changed: want {want:?}, got {answer}"));
    }
    let block = field(answer, "block")?;
    let entry = list(block, "entries")?.iter().find(|entry| entry.get("table").and_then(Value::as_str) == Some("unit_versions")).ok_or_else(|| format!("the block holds no unit versions: {block}"))?;
    let root = hash(entry, "root")?;
    for changed in list(answer, "changed")? {
        proof(changed)?.verify(hash(changed, "leaf")?, root).map_err(|refused| format!("the proof of {changed} does not lead to its table's root: {refused:?}"))?;
    }
    let stated: BTreeSet<String> = texts(list(answer, "facts")?, "unit")?.into_iter().collect();
    let grant = field(answer, "grant")?;
    if text(answer, "outcome")? != "applied"
        || text(answer, "operation")? != "start"
        || text(answer, "level")? != "unit"
        || field(answer, "narrowed")?.as_bool() != Some(false)
        || text(field(answer, "call")?, "case")? != "generic"
        || text(grant, "operation")? != "start"
        || field(grant, "open")?.as_bool() != Some(true)
        || !stated.contains(&scene.note.to_string())
        || field(answer, "kindVersion")?.as_i64().is_none()
    {
        return Err(format!("the outcome of the starts: want an applied start by primitives under an open start grant, got {answer}"));
    }
    Ok(())
}

/// A call of an operation kind shows the kind it called, and its argument, bound to a sensitive fact, is withheld while the fact it became
/// stays ciphertext: the words are nowhere in the answer. The acts list names the operation and the kind of the same act.
#[test]
fn private_a_calls_sensitive_argument_is_withheld_and_the_acts_list_names_the_call() -> Result<(), String> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    let words = "quick words";
    let call = json!({"kind": {"name": QUICK, "version": 1, "grant": "start", "arguments": [{"parameter": "words", "value": crate::setup::text(words)}], "units": []}});
    let called = scene.client.act_body(&scene.server, &with(body("calls the quick note"), "call", call)?, Operation::Start)?.applied("the call of the quick note")?;
    let read = scene.client.get(&scene.server, &outcome_of(wall, called)?)?;
    let answer = read.answered("the outcome of the call")?;
    let made = field(answer, "call")?;
    let arguments = list(made, "arguments")?;
    if text(made, "case")? != "kind" || text(made, "name")? != QUICK || texts(arguments, "name")? != vec![String::from("words")] {
        return Err(format!("the call: want {QUICK} with its one argument, got {answer}"));
    }
    if arguments.iter().any(|argument| argument.get("shown").and_then(Value::as_bool) != Some(false) || argument.get("value") != Some(&Value::Null)) {
        return Err(format!("a sensitive argument: want it withheld, got {made}"));
    }
    let plain = contract::wire::base64(&base::fact::FactValue::text(words).map_err(shown)?.encode());
    if answer.to_string().contains(words) || answer.to_string().contains(&plain) {
        return Err(format!("the sensitive words stand in the outcome: {answer}"));
    }
    let acts = scene.client.get(&scene.server, &request(wall, "acts?limit=1", Asked::Acts)?)?;
    match list(acts.answered("the newest act")?, "acts")?.as_slice() {
        [act] if text(act, "id")? == called.to_string() && text(act, "operation")? == "start" && text(act, "called")? == QUICK => Ok(()),
        other => Err(format!("the newest act: want the start {called} by the call of {QUICK}, got {other:?}")),
    }
}

/// An act that joins a member and one that takes it out each show the member and the node, and an act of primitives names no kind called.
#[test]
fn correct_an_outcome_shows_the_member_an_act_took_out() -> Result<(), String> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    let acts = scene.client.get(&scene.server, &request(wall, "acts?limit=2", Asked::Acts)?)?;
    let newest = list(acts.answered("the two newest acts")?, "acts")?;
    for (act, (operation, joined)) in newest.iter().zip([("leave", false), ("join", true)]) {
        if text(act, "operation")? != operation || field(act, "called")? != &Value::Null {
            return Err(format!("an act of the list: want a {operation} that called no kind, got {act}"));
        }
        let transaction = base::id::parse(text(act, "id")?).map_err(shown)?;
        let read = scene.client.get(&scene.server, &outcome_of(wall, transaction)?)?;
        let answer = read.answered("the outcome of a membership's act")?;
        match list(answer, "memberships")?.as_slice() {
            [row] if text(row, "node")? == scene.node.to_string() && text(row, "member")? == scene.second.to_string() && field(row, "joined")?.as_bool() == Some(joined) => {}
            other => return Err(format!("the {operation}: want the one row of {} in {}, got {other:?}", scene.second, scene.node)),
        }
    }
    if newest.len() == 2 { Ok(()) } else { Err(format!("want the two newest acts, got {newest:?}")) }
}

/// A reader whose read grant reaches only its own units is told the call and the grant are left out, is shown no record of another agent's
/// act, and of its own act only the one fact its grant opens.
#[test]
fn private_a_narrow_reader_sees_only_what_its_grant_reaches() -> Result<(), String> {
    let scene = Narrow::built()?;
    let wall = scene.client.wall;
    scene.client.get(&scene.server, &request(wall, "acts", Asked::Acts)?)?.refused(403, "JG1032", "the narrow reader's acts list")?;
    let mut seen = (false, false);
    for transaction in [scene.starts_act, scene.other_act] {
        let read = scene.client.get(&scene.server, &outcome_of(wall, transaction)?)?;
        let answer = read.answered("an outcome read under a narrow grant")?;
        if field(answer, "narrowed")?.as_bool() != Some(true) || answer.get("call").is_some() || answer.get("grant").is_some() {
            return Err(format!("a narrow reader's outcome: want no call and no grant, got {answer}"));
        }
        let shown_text = answer.to_string();
        if shown_text.contains(&scene.theirs.to_string()) {
            return Err(format!("a narrow reader was shown the second agent's unit {}: {answer}", scene.theirs));
        }
        let own = texts(list(answer, "facts")?, "unit")?;
        let attributes: BTreeSet<String> = texts(list(answer, "facts")?, "attribute")?.into_iter().collect();
        if own.contains(&scene.note[0].to_string()) {
            seen.0 = attributes.len() == 1;
        }
        seen.1 = seen.1 || text(answer, "agent")? == scene.other.agent.to_string();
    }
    if seen == (true, true) { Ok(()) } else { Err(format!("want the first agent's note shown with one fact and the second agent's act read, got {seen:?} of {NOTE}")) }
}

/// An agent that holds no read grant is refused JG1032 for a transaction the wall holds and for one it does not, so the refusal does not
/// tell them apart.
#[test]
fn private_a_reader_with_no_read_grant_learns_nothing_of_a_transaction() -> Result<(), String> {
    let scene = Narrow::built()?;
    let wall = scene.other.wall;
    scene.client.get(&scene.server, &request(wall, "acts?limit=1", Asked::Acts)?)?.refused(403, "JG1032", "the narrow reader's acts list")?;
    let held = match &[scene.starts_act, scene.other_act][..] {
        [held, _] => *held,
        other => return Err(format!("want the first stored act, got {other:?}")),
    };
    scene.other.get(&scene.server, &outcome_of(wall, held)?)?.refused(403, "JG1032", "an outcome with no read grant")?;
    scene.other.get(&scene.server, &outcome_of(wall, base::id::issue())?)?.refused(403, "JG1032", "an unknown outcome with no read grant")
}
