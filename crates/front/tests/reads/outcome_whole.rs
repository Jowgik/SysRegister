//! `GET /v1/walls/{wall}/outcomes/{transaction}` read whole (defects.md row 139), and what each act of the acts list called.

use crate::asked::{field, list, request, text, texts};
use crate::setup::{Ask, NOTE, Narrow, QUICK, Scene, body, with};
use action::operation::Operation;
use base::id::Uuid;
use contract::wire::{Asked, bytes};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use support::failure::Failure;

/// The read of the outcome of `transaction` on `wall`.
fn outcome_of(wall: Uuid, transaction: Uuid) -> Result<Ask, Failure> {
    Ask::of(wall, &format!("outcomes/{transaction}"), Asked::Outcome, transaction)
}

/// The 32 bytes of the base64 field `name` of `value`.
fn hash(value: &Value, name: &str) -> Result<[u8; 32], Failure> {
    bytes(text(value, name)?)?.try_into().map_err(|held: Vec<u8>| Failure::unequal("the length of a hash", &32_usize, &held.len()).within(name))
}

/// The proof a changed version carries, as the seal reads one.
fn proof(changed: &Value) -> Result<seal::tree::Proof, Failure> {
    let shown_proof = field(changed, "proof")?;
    let number = |name: &str| field(shown_proof, name)?.as_i64().ok_or_else(|| Failure::missing("number", shown_proof).within(name));
    let path = list(shown_proof, "path")?
        .iter()
        .map(|sibling| bytes(sibling.as_str().ok_or_else(|| Failure::missing("text of a sibling", sibling))?)?.try_into().map_err(|held: Vec<u8>| Failure::unequal("the length of a sibling", &32_usize, &held.len())))
        .collect::<Result<Vec<[u8; 32]>, Failure>>()?;
    Ok(seal::tree::Proof::parse(usize::try_from(number("index")?)?, number("size")?, path)?)
}

/// The act that started four units shows each with the proof that leads its leaf to its table's root in the block that seals it, the
/// facts it stated, the kind version it ran under, the operation it called and the open grant it used.
#[test]
fn correct_an_outcome_shows_the_records_changed_with_proofs_that_hold() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let [began, _closed, _stated] = scene.acts;
    let read = scene.client.get(&scene.server, &outcome_of(scene.client.wall, began)?)?;
    let answer = read.answered("the outcome of the starts")?;
    let units: BTreeSet<String> = texts(list(answer, "changed")?, "unit")?.into_iter().collect();
    let want: BTreeSet<String> = [scene.note, scene.later, scene.first, scene.second].iter().map(Uuid::to_string).collect();
    if units != want {
        return Err(Failure::unequal("the records changed", &want, answer));
    }
    let block = field(answer, "block")?;
    let entry = list(block, "entries")?.iter().find(|entry| entry.get("table").and_then(Value::as_str) == Some("unit_versions")).ok_or_else(|| Failure::missing("table of unit versions", block))?;
    let root = hash(entry, "root")?;
    for changed in list(answer, "changed")? {
        proof(changed)?.verify(hash(changed, "leaf")?, root).map_err(|refused| Failure::from(refused).within(&("the proof under its table's root", changed)))?;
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
        return Err(Failure::unequal("the outcome of the starts", "an applied start by primitives under an open start grant", answer));
    }
    Ok(())
}

/// A call of an operation kind shows the kind it called, and its argument, bound to a sensitive fact, is withheld while the fact it became
/// stays ciphertext: the words are nowhere in the answer. The acts list names the operation and the kind of the same act.
#[test]
fn private_a_calls_sensitive_argument_is_withheld_and_the_acts_list_names_the_call() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    let words = "quick words";
    let call = json!({"kind": {"name": QUICK, "version": 1_i64, "grant": "start", "arguments": [{"parameter": "words", "value": crate::setup::text(words)}], "units": []}});
    let called = scene.client.act_body(&scene.server, &with(body("calls the quick note"), "call", call)?, &Operation::Start)?.applied("the call of the quick note")?;
    let read = scene.client.get(&scene.server, &outcome_of(wall, called)?)?;
    let answer = read.answered("the outcome of the call")?;
    let made = field(answer, "call")?;
    let arguments = list(made, "arguments")?;
    if text(made, "case")? != "kind" || text(made, "name")? != QUICK || texts(arguments, "name")? != vec![String::from("words")] {
        return Err(Failure::unequal("the kind called with its one argument", QUICK, answer));
    }
    if arguments.iter().any(|argument| argument.get("shown").and_then(Value::as_bool) != Some(false) || argument.get("value") != Some(&Value::Null)) {
        return Err(Failure::unequal("a sensitive argument", "withheld", made));
    }
    let plain = contract::wire::base64(&base::fact::FactValue::text(words)?.encode());
    if answer.to_string().contains(words) || answer.to_string().contains(&plain) {
        return Err(Failure::unequal("the sensitive words in the outcome", "unshown", answer));
    }
    let acts = scene.client.get(&scene.server, &request(wall, "acts?limit=1", Asked::Acts)?)?;
    match list(acts.answered("the newest act")?, "acts")?.as_slice() {
        [act] if text(act, "id")? == called.to_string() && text(act, "operation")? == "start" && text(act, "called")? == QUICK => Ok(()),
        other => Err(Failure::unequal("the newest act, a start by a call", &(called, QUICK), &other)),
    }
}

/// An act that joins a member and one that takes it out each show the member and the node, and an act of primitives names no kind called.
#[test]
fn correct_an_outcome_shows_the_member_an_act_took_out() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    let acts = scene.client.get(&scene.server, &request(wall, "acts?limit=2", Asked::Acts)?)?;
    let newest = list(acts.answered("the two newest acts")?, "acts")?;
    for (act, (operation, joined)) in newest.iter().zip([("leave", false), ("join", true)]) {
        if text(act, "operation")? != operation || field(act, "called")? != &Value::Null {
            return Err(Failure::unequal("the operation of an act that called no kind", &operation, act));
        }
        let transaction = base::id::parse(text(act, "id")?)?;
        let read = scene.client.get(&scene.server, &outcome_of(wall, transaction)?)?;
        let answer = read.answered("the outcome of a membership's act")?;
        match list(answer, "memberships")?.as_slice() {
            [row] if text(row, "node")? == scene.node.to_string() && text(row, "member")? == scene.second.to_string() && field(row, "joined")?.as_bool() == Some(joined) => {}
            other => return Err(Failure::unequal("the one row of the member in the node", &(scene.second, scene.node), &other).within(&operation)),
        }
    }
    if newest.len() == 2 { Ok(()) } else { Err(Failure::unequal("the number of the newest acts", &2, &newest)) }
}

/// A reader whose read grant reaches only its own units is told the call and the grant are left out, is shown no record of another agent's
/// act, and of its own act only the one fact its grant opens.
#[test]
fn private_a_narrow_reader_sees_only_what_its_grant_reaches() -> Result<(), Failure> {
    let scene = Narrow::built()?;
    let wall = scene.client.wall;
    scene.client.get(&scene.server, &request(wall, "acts", Asked::Acts)?)?.refused(403, "JG1032", "the narrow reader's acts list")?;
    let mut seen = (false, false);
    for transaction in [scene.starts_act, scene.other_act] {
        let read = scene.client.get(&scene.server, &outcome_of(wall, transaction)?)?;
        let answer = read.answered("an outcome read under a narrow grant")?;
        if field(answer, "narrowed")?.as_bool() != Some(true) || answer.get("call").is_some() || answer.get("grant").is_some() {
            return Err(Failure::unequal("a narrow reader's outcome", "no call and no grant", answer));
        }
        let shown_text = answer.to_string();
        if shown_text.contains(&scene.theirs.to_string()) {
            return Err(Failure::standing("the second agent's unit, shown to a narrow reader", &[scene.theirs]).within(answer));
        }
        let own = texts(list(answer, "facts")?, "unit")?;
        let attributes: BTreeSet<String> = texts(list(answer, "facts")?, "attribute")?.into_iter().collect();
        if own.contains(&scene.note[0].to_string()) {
            seen.0 = attributes.len() == 1;
        }
        seen.1 = seen.1 || text(answer, "agent")? == scene.other.agent.to_string();
    }
    if seen == (true, true) { Ok(()) } else { Err(Failure::unequal("the first agent's note shown with one fact and the second agent's act read", &(true, true), &seen).within(NOTE)) }
}

/// An agent that holds no read grant is refused JG1032 for a transaction the wall holds and for one it does not, so the refusal does not
/// tell them apart.
#[test]
fn private_a_reader_with_no_read_grant_learns_nothing_of_a_transaction() -> Result<(), Failure> {
    let scene = Narrow::built()?;
    let wall = scene.other.wall;
    scene.client.get(&scene.server, &request(wall, "acts?limit=1", Asked::Acts)?)?.refused(403, "JG1032", "the narrow reader's acts list")?;
    let held = match &[scene.starts_act, scene.other_act][..] {
        [held, _] => *held,
        other => return Err(Failure::missing("first stored act", &other)),
    };
    scene.other.get(&scene.server, &outcome_of(wall, held)?)?.refused(403, "JG1032", "an outcome with no read grant")?;
    scene.other.get(&scene.server, &outcome_of(wall, base::id::issue())?)?.refused(403, "JG1032", "an unknown outcome with no read grant")
}
