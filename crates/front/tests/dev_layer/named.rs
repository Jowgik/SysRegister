//! Units started, changed, listed and read by kind and fact names, over real HTTP. A name is turned into the attribute the wall declares by
//! `POST /v1/walls/{wall}/acts/named`; the developer signs the body it answers and posts it to the one acts route, so every write is the
//! engine's own typed act. Every refusal is asserted by its exact code.

use crate::harness::{Deployer, Reply, Server, KeyedWall};
use support::failure::Failure;
use crate::product::{Made, notes};
use action::operation::Operation;
use base::fact::FactValue;
use base::id::{self, Uuid};
use serve::deploy::Target;
use contract::wire::{Asked, base64};
use serde_json::{Value, json};

/// The engine's code of a name no declaration of the wall holds.
const NAME_UNKNOWN: &str = "JG1550";

/// A product with its sandbox wall holding the notes kind, and the project the names are of.
struct Notes {
    server: Server,
    project: KeyedWall,
    sandbox: KeyedWall,
}

impl Notes {
    fn made() -> Result<Self, Failure> {
        let server = Server::start()?;
        let made = Made::started(&server)?;
        let sandbox = made.sandbox(&server)?;
        let answers = Deployer { server: &server, project: &made.project, wall: &sandbox, target: Target::Sandbox }.run(&notes())?;
        if !answers.last().is_some_and(serve::deploy::DeployAnswer::done) {
            return Err(Failure::missing("end of the deploy", &answers));
        }
        Ok(Self { server, project: made.project, sandbox })
    }

    /// The body of an act that asks for nothing, with `part` set to `value`.
    fn body(reason: &str, part: &str, value: Value) -> Value {
        let mut body = json!({
            "reason": reason,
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
        });
        if let Value::Object(parts) = &mut body {
            let _earlier = parts.insert(String::from(part), value);
        }
        body
    }

    /// A fact written with its name.
    fn fact(name: &str, words: &str) -> Value {
        json!({"name": name, "value": {"type": "text", "value": words}, "stance": "assert"})
    }

    /// The translation request of `text`, proven by `proof`.
    fn translate(&self, text: &str, proof: &Value) -> Result<Reply, Failure> {
        let body = json!({"project": self.project.wall.to_string(), "body": text, "proof": proof});
        self.server.send("POST", &format!("/v1/walls/{}/acts/named", self.sandbox.wall), None, Some(&body))
    }

    /// The proof of the translation of `text`, signed by the sandbox wall's key.
    fn proof_of(&self, text: &str) -> Result<Value, Failure> {
        self.sandbox.proof_json(Asked::Written.named(self.sandbox.wall, text)?)
    }

    /// `body` written with names, turned into the engine's body, signed for `operation` and posted: the act's reply.
    fn written(&self, body: &Value, operation: &Operation) -> Result<Reply, Failure> {
        let text = body.to_string();
        let turned = self.translate(&text, &self.proof_of(&text)?)?;
        if turned.status != 200 {
            return Ok(turned);
        }
        let (exact, hash) = (turned.text("body", "the translation")?, turned.text("hash", "the translation")?);
        let want = base64(&engine::command::Written::hash_of(exact.as_bytes())?);
        if hash != want {
            return Err(Failure::unequal("the hash of the exact body", &want, &hash));
        }
        self.sandbox.act_text(&self.server, &exact, operation)
    }

    /// The unit read by the names asked, by the sandbox wall's key.
    fn read(&self, unit: Uuid, names: &[&str]) -> Result<Reply, Failure> {
        let asked: Vec<String> = names.iter().map(|name| String::from(*name)).collect();
        let proof = self.sandbox.proof_json(Asked::Looked.listing(unit, &asked)?)?;
        let body = json!({"project": self.project.wall.to_string(), "names": asked, "proof": proof});
        self.server.send("POST", &format!("/v1/walls/{}/units/{unit}/named", self.sandbox.wall), None, Some(&body))
    }

    /// The units of the kind `Note`, as the wall lists them.
    fn listed(&self) -> Result<Reply, Failure> {
        let proof = self.sandbox.proof_json(Asked::Units.named(self.sandbox.wall, "Note")?)?;
        self.server.send("GET", &format!("/v1/walls/{}/units?kind=Note", self.sandbox.wall), Some(&proof), None)
    }
}

/// The value a text fact holds, as a read shows it.
fn held(words: &str) -> Result<String, Failure> {
    Ok(base64(&FactValue::text(words)?.encode()))
}

/// A note is started by the names of its kind and facts, changed, listed under its kind's name and read by names with its versions.
#[test]
fn correct_a_unit_is_started_changed_listed_and_read_by_names() -> Result<(), Failure> {
    let notes = Notes::made()?;
    let start = Notes::body("starts a note", "starts", json!([{"kind": "Note", "facts": [Notes::fact("status", "draft"), Notes::fact("title", "first note")]}]));
    let units = notes.written(&start, &Operation::Start)?;
    let unit = *units.units()?.first().ok_or_else(|| Failure::missing("one unit", &units))?;
    let change = Notes::body("publishes it", "changes", json!([{"target": {"unit": unit.to_string()}, "facts": [Notes::fact("status", "published")]}]));
    let _published = notes.written(&change, &Operation::State)?.applied("the note published")?;
    let listed = notes.listed()?;
    let listed_units = listed.body.get("units").and_then(Value::as_array).ok_or_else(|| Failure::missing("units", &listed))?;
    if listed_units.len() != 1 || listed_units.first().and_then(|each| each.get("unit")).and_then(Value::as_str) != Some(unit.to_string().as_str()) {
        return Err(Failure::unequal("the one note listed under its kind", &[unit], &listed));
    }
    let read = notes.read(unit, &["status", "title"])?;
    let facts = read.body.get("facts").and_then(Value::as_array).ok_or_else(|| Failure::missing("facts", &read))?;
    let (published, first) = (held("published")?, held("first note")?);
    let stated = |name: &str, want: &str| facts.iter().any(|fact| fact.get("name").and_then(Value::as_str) == Some(name) && fact.get("stated") == Some(&json!(true)) && fact.get("value").and_then(Value::as_str) == Some(want));
    if read.status != 200 || !stated("status", &published) || !stated("title", &first) {
        return Err(Failure::unequal("the facts read by name", &[("status", &published), ("title", &first)], &read));
    }
    let versions = read.body.get("versions").and_then(Value::as_array).ok_or_else(|| Failure::missing("versions", &read))?;
    let named_in = |at: usize| {
        versions.get(at).and_then(|version| version.get("facts")).and_then(Value::as_array).map(|each| {
            let mut names: Vec<&str> = each.iter().filter_map(|fact| fact.get("name").and_then(Value::as_str)).collect();
            names.sort_unstable();
            names
        })
    };
    if versions.len() != 2 || named_in(0) != Some(vec!["status", "title"]) ||named_in(1) != Some(vec!["status"]) {
        return Err(Failure::unequal("the names each of the two versions states", &(["status", "title"], ["status"]), &read));
    }
    Ok(())
}

/// A name the wall declares no fact of is refused with its code and states nothing; a kind it holds no version of is refused.
#[test]
fn correct_an_undeclared_name_and_an_unknown_kind_are_refused() -> Result<(), Failure> {
    let notes = Notes::made()?;
    let unnamed = Notes::body("starts a note", "starts", json!([{"kind": "Note", "facts": [Notes::fact("colour", "red")]}]));
    notes.written(&unnamed, &Operation::Start)?.refused(400, NAME_UNKNOWN, "a fact name no declaration holds")?;
    let nokind = Notes::body("starts a thing", "starts", json!([{"kind": "Thing", "facts": [Notes::fact("status", "draft")]}]));
    notes.written(&nokind, &Operation::Start)?.refused(404, "JG1529", "a kind the wall holds none of")?;
    let both = Notes::body("starts a note", "starts", json!([{"kind": "Note", "facts": [{"name": "status", "attribute": "x", "value": {"type": "text", "value": "draft"}, "stance": "assert"}]}]));
    notes.written(&both, &Operation::Start)?.refused(400, "JG1502", "a fact that names both a name and an attribute")?;
    let listed = notes.listed()?;
    if listed.body.get("units").and_then(Value::as_array).is_some_and(Vec::is_empty) { Ok(()) } else { Err(Failure::unequal("the count of notes the refused acts started", &0, &listed)) }
}

/// A translation and a read are signed requests: a body changed after it was signed, and a proof of another secret, are refused.
#[test]
fn enforced_a_translation_and_a_read_by_names_need_the_wall_keys_proof() -> Result<(), Failure> {
    let notes = Notes::made()?;
    let signed = Notes::body("starts a note", "starts", json!([{"kind": "Note", "facts": [Notes::fact("status", "draft")]}])).to_string();
    let sent = Notes::body("starts a note", "starts", json!([{"kind": "Note", "facts": [Notes::fact("status", "published")]}])).to_string();
    notes.translate(&sent, &notes.proof_of(&signed)?)?.refused(403, "JG411", "a body changed after it was signed")?;
    let forged = notes.sandbox.forged_json(Asked::Written.named(notes.sandbox.wall, &sent)?)?;
    notes.translate(&sent, &forged)?.refused(403, "JG411", "a proof of another secret under the wall's key")?;
    notes.read(id::issue(), &["status"])?.refused(404, "JG1527", "a unit the wall holds none of")
}
