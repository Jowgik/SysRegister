//! What the front answers a refusal with, over real HTTP: a deploy refused again answers as the first did, in the body, with every unit
//! that breaks the version, what it applied and what is left to sign (design.md 4.7: "the refusal names each one"); and a refusal the
//! front passes up from a unit below carries that unit's words (ADR 0005 section 5). The harness is the one of `tests/by_name`, read
//! through `#[path]` so there is one copy of it. No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

#[path = "../by_name/harness.rs"]
mod harness;

use action::operation::Operation;
use base::id::Uuid;
use contract::names::Names;
use contract::wire::Environment;
use harness::{Deployer, KeyedWall, Reply, Server};
use serde_json::{Value, json};
use serve::deploy::{Deploy, DeployAnswer, Target};
use support::failure::{Failure, same};
use trigger::claim::Custom;

/// The engine's code of a move that units break.
const MOVE_BREAKS_UNIT: &str = "JG1259";

/// A definitions file of one kind, a note that moves by `steps` between draft, published and archived.
fn file(steps: &Value) -> String {
    let status = json!({"type": "text", "shortest": 1_i64, "longest": 40_i64,"format": ["letter", "space"], "choices": {"only": ["draft", "published", "archived"]}});
    json!({"kinds": [{
        "name": "Note", "atom": "entity", "access": "open", "state": "status", "first": "draft", "steps": steps,
        "facts": [{"name": "status", "sensitive": false, "required": true, "limits": status}],
    }]})
    .to_string()
}

/// A body that asks for nothing but its part `part`, set to `value`.
fn body(reason: &str, part: &str, value: Value) -> Result<Value, Failure> {
    let mut body = json!({
        "reason": reason, "declarations": [], "kinds_declared": [], "nodes_begun": [], "transfers": [], "starts": [], "changes": [],
        "reads": [], "joins": [], "leaves": [], "keys_begun": [], "keys_ended": [], "trigger_facts": [], "trigger_under": "generic",
        "action_facts": [], "transaction_facts": [], "transaction_under": "generic", "call": "nothing",
    });
    let Some(parts) = body.as_object_mut() else {
        return Err(Failure::missing("object", &body));
    };
    let _earlier = parts.insert(String::from(part), value);
    Ok(body)
}

/// The words and the next step a reply carries.
fn said(reply: &Reply) -> (Option<&str>, Option<&str>) {
    let text = |field: &str| reply.body.get(field).and_then(Value::as_str);
    (text("says"), text("next"))
}

/// The end of a deploy: its last answer.
fn last(answers: &[DeployAnswer]) -> Result<&DeployAnswer, Failure> {
    answers.last().ok_or_else(|| Failure::missing("answer", answers))
}

#[test]
fn correct_a_deploy_refused_again_names_every_unit_and_keeps_what_is_applied_and_left_to_sign() -> Result<(), Failure> {
    let server = Server::start()?;
    let project = KeyedWall::found(&server, &Environment::Live)?;
    let sandbox = KeyedWall::found_under(&server, &Environment::Sandbox, &project)?;
    let deployer = Deployer { server: &server, project: &project, wall: &sandbox, target: Target::Sandbox };
    let first = deployer.run(&file(&json!([{"from": "draft", "to": "published"}, {"from": "published", "to": "draft"}])))?;
    if !last(&first)?.done() {
        return Err(Failure::missing("end of the first deploy", &first));
    }
    let status = Names::of(project.wall).attribute("status")?;
    let stated = |held: &str| json!({"attribute": status.to_string(), "value": {"type": "text", "value": held}, "stance": "assert"});
    let starts = json!([{"kind": "Note", "version": 1_i64, "facts": [stated("draft")]}, {"kind": "Note", "version": 1_i64, "facts": [stated("draft")]}]);
    let made = sandbox.act_body(&server, &body("starts two notes", "starts", starts)?, &Operation::Start)?;
    let _started = made.applied("the notes started")?;
    let mut units: Vec<String> = made.units()?.iter().map(Uuid::to_string).collect();
    units.sort();
    let changes: Vec<Value> = units.iter().map(|unit| json!({"target": {"unit": unit}, "facts": [stated("published")]})).collect();
    let published = sandbox.act_body_with_key(&server, &body("publishes them", "changes", Value::Array(changes))?, &Operation::State, Custom::Key(String::from("publish-once")))?;
    let _published = published.applied("the notes published")?;
    let kinds = sandbox.kinds(&server)?.body;

    // The second version names no published state, so both notes break it.
    let breaking = file(&json!([{"from": "draft", "to": "archived"}]));
    let answers = deployer.run(&breaking)?;
    let refused = last(&answers)?.refused().ok_or_else(|| Failure::missing("refused move", &answers))?;
    same("the units the first refusal names", refused.units(), units.as_slice())?;
    for time in ["the second deploy", "the third deploy"] {
        let answers = deployer.run(&breaking)?;
        let again = last(&answers)?;
        let repeated = again.refused().ok_or_else(|| Failure::missing("refused move", &answers).within(time))?;
        same("the code of the refusal again", repeated.code(), MOVE_BREAKS_UNIT)?;
        same("the units the refusal again names", repeated.units(), units.as_slice())?;
        // The refusal is recorded once, by the first one's transaction, so a repeat names that one.
        same("the transaction that records the refusal", &repeated.transaction, &refused.transaction)?;
        same("the acts applied, the steps left to sign and the end", &(again.applied().len(), again.next().len(), again.done()), &(0, 1, false))?;
    }
    same("the kinds the wall holds after the refused moves", &sandbox.kinds(&server)?.body, &kinds)
}

#[test]
fn correct_a_refusal_passed_up_carries_the_words_of_the_unit_that_owns_it() -> Result<(), Failure> {
    let server = Server::start()?;
    let wall = KeyedWall::found(&server, &Environment::Live)?;
    let hash = Deploy::asked(wall.wall, &Target::Production)?;
    let forged = Deploy::request(&file(&json!([])), &Target::Production, wall.wall, &wall.forged(hash)?, &wall.proof(hash)?, &[])?;
    let reply = server.send("POST", &format!("/v1/walls/{}/deploy", wall.wall), None, Some(&forged))?;
    reply.refused(403, "JG411", "a proof signed with another secret")?;
    same("the words of the trigger unit", &said(&reply), &(Some("The proof is not the proof of these fields under that key."), Some("Sign the exact fields again with the key's private half.")))?;
    // The engine writes no words for a founding it does not apply: the code and the cause stand alone, with none made up.
    let unproven = KeyedWall::found_unproven(&server, Environment::Sandbox)?;
    same("the code of the founding", &unproven.body.get("code").and_then(Value::as_str), &Some("JG661"))?;
    same("the words of a code that has none", &said(&unproven), &(None, None))
}
