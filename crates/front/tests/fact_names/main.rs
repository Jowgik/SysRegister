//! Every fact of a wall's kinds readable by its name and declared type (ADR 0005, ADR 0004; founder, 2026-11-27, on the portal's Table
//! Editor showing raw attribute ids: "it shows raw UUID. is this correct behaviour?"), over real HTTP: a definitions file with two kinds
//! deployed to a sandbox wall, the kinds read naming each fact with its type and limits, a unit's versions read naming each fact, the
//! engine's own state attribute named "state", and a fact declared without a name read as a null name, never a guess. Tests use no
//! assert macro (clippy.toml): each returns `Result<(), Failure>`.

mod harness;
mod units;

use action::operation::Operation;
use base::id::Uuid;
use contract::names::Names;
use contract::wire::Environment;
use harness::{Deployer, Server, KeyedWall};
use serde_json::{Value, json};
use support::failure::Failure;
use unit::access::Access;
use unit::records::{Entity, Sensitivity};
use unit::shelf::Shelf;

/// A project wall (live) and a developer's sandbox wall under it, the file deployed to the wall.
struct Product {
    server: Server,
    project: KeyedWall,
    sandbox: KeyedWall,
}

/// The definitions file: a note with a status and a title, and a stock with the same status and a count.
fn file() -> String {
    let text = |only: &Value| json!({"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": only});
    let status = json!({"name": "status", "sensitive": false, "required": true, "limits": text(&json!({"only": ["draft", "published"]}))});
    json!({"kinds": [
        {
            "name": "Note",
            "atom": "entity",
            "access": "open",
            "state": "status",
            "first": "draft",
            "steps": [{"from": "draft", "to": "published"}],
            "facts": [status.clone(), {"name": "title", "sensitive": false, "required": true, "limits": text(&json!("any"))}],
        },
        {
            "name": "Stock",
            "atom": "entity",
            "access": "open",
            "state": "status",
            "first": "draft",
            "steps": [{"from": "draft", "to": "published"}],
            "facts": [status, {"name": "count", "sensitive": false, "required": false, "limits": {"type": "number", "least": 0, "most": 1000}}],
        },
    ]})
    .to_string()
}

impl Product {
    /// The product with the file deployed to its sandbox wall.
    fn deployed() -> Result<Self, Failure> {
        let server = Server::start()?;
        let project = KeyedWall::found(&server, &Environment::Live)?;
        let sandbox = KeyedWall::found_under(&server, &Environment::Sandbox, &project)?;
        let answers = Deployer { server: &server, project: &project, wall: &sandbox }.run(&file())?;
        if !answers.last().is_some_and(serve::deploy::DeployAnswer::done) {
            return Err(Failure::missing("end of the deploy", &answers));
        }
        Ok(Self { server, project, sandbox })
    }

    /// The attribute the project gives `name`.
    fn attribute(&self, name: &str) -> Result<Uuid, Failure> {
        Ok(Names::of(self.project.wall).attribute(name)?)
    }
}

/// A body that asks for nothing: its reason and every part present, empty, with `part` set to `value`.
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

/// `body` with the part `part` set to `value`.
fn with(mut body: Value, part: &str, value: Value) -> Result<Value, Failure> {
    let Some(parts) = body.as_object_mut() else {
        return Err(Failure::missing("object", &body));
    };
    let _earlier = parts.insert(String::from(part), value);
    Ok(body)
}

/// A text fact by its attribute.
fn text_fact(attribute: Uuid, words: &str) -> Value {
    json!({"attribute": attribute.to_string(), "value": {"type": "text", "value": words}, "stance": "assert"})
}

/// The fact of `kind` in the kinds answer whose attribute is `attribute`.
fn fact_of<'a>(kinds: &'a Value, kind: &str, attribute: Uuid) -> Result<&'a Value, Failure> {
    let listed = kinds.get("kinds").and_then(Value::as_array).ok_or_else(|| Failure::missing("kinds", kinds))?;
    let held = listed.iter().find(|each| each.get("name").and_then(Value::as_str) == Some(kind)).ok_or_else(|| Failure::missing("kind", kinds).within(kind))?;
    let facts = held.get("facts").and_then(Value::as_array).ok_or_else(|| Failure::missing("facts", held))?;
    facts.iter().find(|each| each.get("attribute").and_then(Value::as_str) == Some(attribute.to_string().as_str())).ok_or_else(|| Failure::missing("fact", held).within(&attribute))
}

/// The fact must be named `name`, of the type `fact_type`.
fn named_as(fact: &Value, name: &str, fact_type: &str) -> Result<(), Failure> {
    if fact.get("name").and_then(Value::as_str) == Some(name) && fact.get("type").and_then(Value::as_str) == Some(fact_type) {
        Ok(())
    } else {
        Err(Failure::unequal("the name and the type of a fact", &(name, fact_type), fact))
    }
}

/// The kinds read of a wall that holds two deployed kinds names every fact of each with its declared type and limits, a fact two kinds
/// share by one name in both, and the engine's own state attribute of the Agent kind as "state".
#[test]
fn correct_the_kinds_read_names_every_fact_with_its_type() -> Result<(), Failure> {
    let product = Product::deployed()?;
    let kinds = product.sandbox.kinds(&product.server)?;
    if kinds.status != 200 {
        return Err(Failure::unequal("the status of the kinds read", &200, &kinds));
    }
    for (kind, name, fact_type) in [("Note", "status", "text"), ("Note", "title", "text"), ("Stock", "status", "text"), ("Stock", "count", "number")] {
        named_as(fact_of(&kinds.body, kind, product.attribute(name)?)?, name, fact_type)?;
    }
    let count = fact_of(&kinds.body, "Stock", product.attribute("count")?)?;
    let limits = count.get("limits");
    if limits.and_then(|held| held.get("low")).and_then(Value::as_i64) != Some(0) || limits.and_then(|held| held.get("high")).and_then(Value::as_i64) != Some(1000) {
        return Err(Failure::unequal("the limits of the count", &(0, 1000), count));
    }
    named_as(fact_of(&kinds.body, "Agent", contract::state::STATE)?, "state", "text")?;
    Ok(())
}

/// A unit's versions read names each fact a version states, the state attribute among them by its name "state" on an agent.
#[test]
fn correct_the_versions_read_names_each_fact() -> Result<(), Failure> {
    let product = Product::deployed()?;
    let (status, title) = (product.attribute("status")?, product.attribute("title")?);
    let started = body("starts a note", "starts", json!([{"kind": "Note", "version": 1_i64, "facts": [text_fact(status, "draft"), text_fact(title, "first note")]}]));
    let made = product.sandbox.act_body(&product.server, &started, &Operation::Start)?;
    let _applied = made.applied("the note started")?;
    let unit = *made.units()?.first().ok_or_else(|| Failure::missing("one unit", &made))?;
    let read = product.sandbox.versions(&product.server, unit)?;
    let versions = read.body.get("versions").and_then(Value::as_array).ok_or_else(|| Failure::missing("versions", &read))?;
    let facts = versions.first().and_then(|version| version.get("facts")).and_then(Value::as_array).ok_or_else(|| Failure::missing("facts", &read))?;
    let mut names: Vec<&str> = facts.iter().filter_map(|fact| fact.get("name").and_then(Value::as_str)).collect();
    names.sort_unstable();
    if read.status != 200 || names != vec!["status", "title"] || facts.len() != 2 {
        return Err(Failure::unequal("the names of the first version's facts", &["status", "title"], &read));
    }
    Ok(())
}

/// A fact declared without a name, as every declaration made before names were stated was, is read with a null name and its attribute:
/// never a guess.
#[test]
fn correct_a_fact_declared_without_a_name_reads_with_a_null_name() -> Result<(), Failure> {
    let product = Product::deployed()?;
    let bare = base::id::issue();
    let loose = Entity::new(bare, "open", Sensitivity::NotSensitive, Access::Open)?;
    let loose = Shelf::<Entity>::of(product.project.wall).declared("Loose", loose)?.1;
    let kind = json!({"class": loose.class().number(), "name": loose.name(), "version": loose.version(), "body": loose.encoded()});
    let fact = json!({"fact": {"attribute": bare.to_string(), "required": false, "limits": {"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": "any"}}});
    let declared = with(body("declares a kind and a fact with no name", "declarations", json!([fact])), "kinds_declared", json!([kind]))?;
    // A wall holds a kind only by a move to its project's version, so the project declares the kind with the fact and reads it back.
    let _declared = product.project.act_body(&product.server, &declared, &Operation::Declare)?.applied("the kind of the bare fact declared")?;
    let kinds = product.project.kinds(&product.server)?;
    let held = fact_of(&kinds.body, "Loose", bare)?;
    if held.get("name") != Some(&Value::Null) || held.get("type").and_then(Value::as_str) != Some("text") {
        return Err(Failure::unequal("the name and the type of the bare fact", &(Value::Null, "text"), held));
    }
    Ok(())
}
