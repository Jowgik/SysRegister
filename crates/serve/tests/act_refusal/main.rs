//! What a refused act is answered with, over real HTTP (ADR 0005 section 5: "words and next step per code"): the words of the unit that owns
//! its code, whether it is refused, refused again or not proven, on the acts route, in the act's outcome and in the deploys list; the units a
//! refused move names and what to change of each; and the contract that states the answers. Each expected word is read from the owning
//! unit's own `words()`, never written here. The harness is the one of `tests/by_name`, read through `#[path]` so there is one copy of it.
//! No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

#[path = "../by_name/harness.rs"]
mod harness;

use action::operation::Operation;
use base::id::Uuid;
use base::words::Said;
use contract::names::Names;
use contract::wire::{Asked, Environment, ProofBody, base64};
use engine::command::Written;
use engine::kind_rules::refusal::Rule;
use harness::{Deployer, KeyedWall, Reply, Server};
use serde_json::{Value, json};
use serve::act_answer::{ActAnswer, FoundingAnswer};
use serve::deploy::{DeployAnswer, Target};
use support::failure::{Failure, same};
use trigger::claim::Custom;

/// The words a unit writes for its code, both parts; a code with none cannot prove that an answer shows them.
fn words(said: &Said) -> Result<(&'static str, &'static str), Failure> {
    match said {
        Said::Own(words) => Ok((words.says(), words.next())),
        Said::Unsaid => Err(Failure::missing("words of the code", said)),
    }
}

/// The value's text field `name`.
fn text<'a>(value: &'a Value, name: &str) -> Result<&'a str, Failure> {
    value.get(name).and_then(Value::as_str).ok_or_else(|| Failure::missing("text field", value).within(name))
}

/// The value shows this outcome, this code and these words.
fn shows(value: &Value, outcome: &str, code: &str, words: (&str, &str)) -> Result<(), Failure> {
    let shown = (text(value, "outcome")?, text(value, "code")?, text(value, "says")?, text(value, "next")?);
    same("the outcome, the code and its words", &shown, &(outcome, code, words.0, words.1))
}

/// A definitions file of one kind, a note that moves by `steps` between draft, published and archived.
fn file(steps: &Value) -> String {
    let status = json!({"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": {"only": ["draft", "published", "archived"]}});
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

/// A product's project and its sandbox wall, which holds the first version of the note and one draft note.
struct Notes {
    server: Server,
    project: KeyedWall,
    sandbox: KeyedWall,
    status: Uuid,
    note: Uuid,
}

impl Notes {
    /// The walls founded, the kind deployed and the note started.
    fn started() -> Result<Self, Failure> {
        let server = Server::start()?;
        let project = KeyedWall::found(&server, &Environment::Live)?;
        let sandbox = KeyedWall::found_under(&server, &Environment::Sandbox, &project)?;
        let status = Names::of(project.wall).attribute("status")?;
        let answers = Deployer { server: &server, project: &project, wall: &sandbox, target: Target::Sandbox }.run(&file(&json!([{"from": "draft", "to": "published"}])))?;
        if !answers.last().is_some_and(DeployAnswer::done) {
            return Err(Failure::missing("end of the deploy", &answers));
        }
        let draft = json!({"attribute": status.to_string(), "value": {"type": "text", "value": "draft"}, "stance": "assert"});
        let made = sandbox.act_body_with_key(&server, &body("starts a note", "starts", json!([{"kind": "Note", "version": 1_i64, "facts": [draft]}]))?, &Operation::Start, Custom::Key(String::from("start-once")))?;
        let _started = made.applied("the note started")?;
        // An applied act refuses nothing: its answer names the unit it made and says nothing.
        same("the words of an applied act", &(made.body.get("code"), made.body.get("says"), made.body.get("next")), &(Some(&Value::Null), Some(&Value::Null), Some(&Value::Null)))?;
        same("an applied act's first marker", &made.body.get("first"), &Some(&json!(true)))?;
        let units = made.units()?;
        let note = *units.first().ok_or_else(|| Failure::missing("unit of the start", &made))?;
        Ok(Self { server, project, sandbox, status, note })
    }

    /// The body that moves the note to archived, a step version 1 does not name.
    fn archives(&self) -> Result<Value, Failure> {
        let archived = json!({"attribute": self.status.to_string(), "value": {"type": "text", "value": "archived"}, "stance": "assert"});
        body("archives the note", "changes", json!([{"target": {"unit": self.note.to_string()}, "facts": [archived]}]))
    }
}

#[test]
fn correct_a_refused_act_and_its_repeat_show_the_words_of_the_unit_that_owns_the_code() -> Result<(), Failure> {
    let notes = Notes::started()?;
    let rule = Rule::StateStepNotAllowed;
    let owned = words(&rule.words())?;
    let refused: Reply = notes.sandbox.act_body(&notes.server, &notes.archives()?, &Operation::State)?;
    refused.refused(409, rule.code(), "a step the kind does not name")?;
    shows(&refused.body, "refused", rule.code(), owned)?;
    same("the units and suggestions of an act that is no move", &(refused.body.get("units"), refused.body.get("suggestions")), &(Some(&json!([])), Some(&json!([]))))?;
    same("a first refusal's first marker", &refused.body.get("first"), &Some(&json!(true)))?;
    same("a first refusal has no attempt history yet", &(refused.body.get("count"), refused.body.get("firstTime"), refused.body.get("lastTime"), refused.body.get("actor")), &(None, None, None, None))?;
    let again = notes.sandbox.act_body(&notes.server, &notes.archives()?, &Operation::State)?;
    again.refused(409, rule.code(), "the same step again")?;
    shows(&again.body, "repeated", rule.code(), owned)?;
    // A repeat names the transaction that records the refusal, the first one's.
    let transaction = text(&refused.body, "transaction")?;
    same("the transaction a repeat names", text(&again.body, "transaction")?, transaction)?;
    same("a repeat carries first:false and its attempt history", &(again.body.get("first"), again.body.get("count"), again.body.get("firstTime"), again.body.get("lastTime")), &(Some(&json!(false)), Some(&json!(2_i64)), refused.body.get("time"), again.body.get("time")))?;
    if again.body.get("actor").and_then(Value::as_str).is_none() {
        return Err(Failure::missing("the actor of a repeated refusal's attempts", &again.body));
    }
    let proof = ProofBody::shown(&notes.sandbox.proof(Asked::Outcome.hash(base::id::parse(transaction)?)?)?);
    let read = notes.server.send("GET", &format!("/v1/walls/{}/outcomes/{transaction}", notes.sandbox.wall), Some(&proof), None)?;
    shows(&read.body, "refused", rule.code(), owned)
}

#[test]
fn correct_an_act_no_key_proves_shows_the_words_of_the_trigger_unit() -> Result<(), Failure> {
    let server = Server::start()?;
    let wall = KeyedWall::found(&server, &Environment::Live)?;
    let refusal = trigger::refusal::Refusal::ProofDoesNotMatch;
    let sent = body("starts nothing", "starts", json!([]))?.to_string();
    let hash = Written::hash_of(sent.as_bytes())?;
    let act = json!({"body": sent, "hash": base64(&hash), "proof": ProofBody::shown(&wall.forged(hash)?)});
    let reply = server.send("POST", &format!("/v1/walls/{}/acts", wall.wall), None, Some(&act))?;
    reply.refused(403, refusal.code(), "an act signed with another secret")?;
    shows(&reply.body, "unproven", refusal.code(), words(&refusal.words())?)?;
    // An unproven act is recorded nowhere, so its answer names no transaction and no time.
    same("the transaction and the time of an unproven act", &(reply.body.get("transaction"), reply.body.get("time")), &(None, None))?;
    same("an unproven act's first marker", &reply.body.get("first"), &None)?;
    // A founding that is not applied is the front's own refusal, never an act's answer.
    let founding = KeyedWall::found_unproven(&server, Environment::Sandbox)?;
    same("the outcome of a founding not applied", &founding.body.get("outcome"), &None)
}

#[test]
fn correct_a_refused_move_shows_its_words_its_unit_and_what_to_change() -> Result<(), Failure> {
    let notes = Notes::started()?;
    let kinds = notes.sandbox.kinds(&notes.server)?.body;
    let published = json!({"attribute": notes.status.to_string(), "value": {"type": "text", "value": "published"}, "stance": "assert"});
    let moved = notes.sandbox.act_body(&notes.server, &body("publishes the note", "changes", json!([{"target": {"unit": notes.note.to_string()}, "facts": [published]}]))?, &Operation::State)?;
    let _published = moved.applied("the note published")?;
    let rule = Rule::MoveBreaksUnit;
    let owned = words(&rule.words())?;
    // The second version names no published state, so the note breaks it.
    let breaking = file(&json!([{"from": "draft", "to": "archived"}]));
    let deployer = Deployer { server: &notes.server, project: &notes.project, wall: &notes.sandbox, target: Target::Sandbox };
    for time in ["the first deploy", "the second deploy"] {
        let answers = deployer.run(&breaking)?;
        let refused = answers.last().and_then(DeployAnswer::refused).ok_or_else(|| Failure::missing("refused move", &answers).within(time))?;
        same("the code of the refused move", refused.code(), rule.code())?;
        same("the words of the refused move", &(refused.says.as_deref(), refused.next.as_deref()), &(Some(owned.0), Some(owned.1)))?;
        let unit = notes.note.to_string();
        same("the units of the refused move", refused.units(), std::slice::from_ref(&unit))?;
        match refused.suggestions.as_slice() {
            [only] if only.unit == unit && only.says.contains("published") => {}
            suggested => return Err(Failure::unequal("one suggestion, for the note and its state", &unit, &suggested).within(time)),
        }
    }
    let target = format!("/v1/walls/{}/deploys", notes.sandbox.wall);
    let proof = ProofBody::shown(&notes.sandbox.proof(Asked::Acts.request(notes.sandbox.wall, "GET", &target, b"")?)?);
    let listed = notes.server.send("GET", &target, Some(&proof), None)?;
    let rows = listed.body.get("deploys").and_then(Value::as_array).ok_or_else(|| Failure::missing("deploys", &listed))?;
    let last = rows.last().ok_or_else(|| Failure::missing("row of the deploys list", &listed))?;
    shows(last, "refused", rule.code(), owned)?;
    same("the kinds the wall holds after the refused moves", &notes.sandbox.kinds(&notes.server)?.body, &kinds)
}

#[test]
fn compatible_the_contract_states_the_answer_of_an_act_and_of_a_founding() -> Result<(), Failure> {
    let server = Server::start()?;
    let contract = server.send("GET", "/v1/contract", None, None)?;
    let routes = contract.body.get("routes").and_then(Value::as_array).ok_or_else(|| Failure::missing("routes", &contract))?;
    for (path, answer) in [("/v1/products/{product}/walls/{wall}/acts", ActAnswer::schema()), ("/v1/walls/{wall}/founding", FoundingAnswer::schema())] {
        let stated: Vec<Option<&Value>> = routes
            .iter()
            .filter(|route| route.get("method").and_then(Value::as_str) == Some("POST") && route.get("path").and_then(Value::as_str) == Some(path))
            .map(|route| route.get("answer"))
            .collect();
        same("the answer the contract states", &stated, &vec![Some(&answer)])?;
    }
    Ok(())
}
