//! `GET /v1/walls/{wall}/kinds`: each kind version in force with its class, name, version, body and declaring transaction.

use crate::setup::{Ask, CIRCLE, Client, NOTE, QUICK, Scene, Server};
use base::id::{self, Uuid};
use contract::wire::Asked;
use serde_json::Value;
use test_units::wall::{STATE, shown};

/// The read of the kinds of `wall`.
fn kinds_of(wall: Uuid) -> Result<Ask, String> {
    Ask::of(wall, "kinds", Asked::Kinds, wall)
}

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, String> {
    value.get(name).ok_or_else(|| format!("no {name} in {value:?}"))
}

fn text<'a>(value: &'a Value, name: &str) -> Result<&'a str, String> {
    field(value, name)?.as_str().ok_or_else(|| format!("{name} is no text in {value:?}"))
}

fn list<'a>(value: &'a Value, name: &str) -> Result<&'a Vec<Value>, String> {
    field(value, name)?.as_array().ok_or_else(|| format!("{name} is no list in {value:?}"))
}

/// The kind of this name an answer lists, each name once.
fn named<'a>(answer: &'a Value, name: &str) -> Result<&'a Value, String> {
    let mut held = list(answer, "kinds")?.iter().filter(|kind| kind.get("name").and_then(Value::as_str) == Some(name));
    match (held.next(), held.next()) {
        (Some(kind), None) => Ok(kind),
        (Some(_first), Some(_second)) => Err(format!("{name} is listed twice in {answer:?}")),
        (None, _none) => Err(format!("{name} is not listed in {answer:?}")),
    }
}

/// The wall's four kinds at the version in force: Agent from the founding, Note at its second version, Circle and the operation Quick note.
#[test]
fn correct_each_kind_in_force_is_read_with_its_class_version_body_and_declaring_transaction() -> Result<(), String> {
    let scene = Scene::built()?;
    let shown = scene.client.get(&scene.server, &kinds_of(scene.client.wall)?)?;
    let answer = shown.answered("the kinds")?;
    if text(answer, "wall")? != scene.client.wall.to_string() || list(answer, "kinds")?.len() != 4 {
        return Err(format!("the kinds: want 4 of the wall {}, got {answer:?}", scene.client.wall));
    }
    let [_note_one, circle_act, note_act, quick_act] = scene.declared;
    // The note: its second version only, entity class, declared by the old-form act, its fact sensitive and its state not.
    let note = named(answer, NOTE)?;
    if field(note, "version")?.as_i64() != Some(2) || text(note, "class_name")? != "entity" || text(note, "transaction")? != note_act.to_string() || text(note, "carried")? != "moved" {
        return Err(format!("the note in force: want version 2, an entity, declared by {note_act}, got {note:?}"));
    }
    let marks: Vec<(String, bool)> = list(note, "facts")?.iter().map(|fact| Ok((text(fact, "attribute")?.to_owned(), field(fact, "sensitive")?.as_bool().ok_or("sensitive is no flag")?))).collect::<Result<_, String>>()?;
    let mut wanted = vec![(scene.state.to_string(), false), (scene.fact.to_string(), true)];
    let mut held = marks;
    held.sort();
    wanted.sort();
    if held != wanted {
        return Err(format!("the note's facts: want {wanted:?}, got {held:?}"));
    }
    let record = field(note, "record")?;
    let steps: Vec<(String, String)> = list(record, "steps")?.iter().map(|step| Ok((text(step, "from")?.to_owned(), text(step, "to")?.to_owned()))).collect::<Result<_, String>>()?;
    if text(record, "state")? != scene.state.to_string() || text(record, "first")? != "open" || text(record, "access")? != "open" || steps != vec![(String::from("closed"), String::from("open")), (String::from("open"), String::from("closed"))] {
        return Err(format!("the note's states: want {} from open, closed and open stepping both ways, got {record:?}", scene.state));
    }
    let rules = list(record, "rules")?;
    match rules.as_slice() {
        [rule] if text(rule, "operator")? == "not_equal" && text(rule, "left")?.contains(&scene.fact.to_string()) && text(rule, "right")?.contains("forbidden") && field(rule, "reads_time")?.as_bool() == Some(false) => {}
        other => return Err(format!("the note's rules: want fact {} not equal to \"forbidden\", got {other:?}", scene.fact)),
    }
    // The circle: a membership kind, declared by its own act, its state attribute and access read.
    let circle = named(answer, CIRCLE)?;
    let node = field(circle, "node")?;
    if text(circle, "class_name")? != "membership" || text(circle, "transaction")? != circle_act.to_string() || text(node, "access")? != "open" || field(circle, "record").is_ok() {
        return Err(format!("the circle: want a membership declared by {circle_act} with a node body, got {circle:?}"));
    }
    // The operation: one fact parameter and one step.
    let quick = named(answer, QUICK)?;
    let operation = field(quick, "operation")?;
    let parameters: Vec<(String, String)> = list(operation, "parameters")?.iter().map(|each| Ok((text(each, "name")?.to_owned(), text(each, "holds")?.to_owned()))).collect::<Result<_, String>>()?;
    let steps: Vec<&str> = list(operation, "expansion")?.iter().map(|step| text(step, "step")).collect::<Result<_, String>>()?;
    if text(quick, "class_name")? != "operation" || text(quick, "transaction")? != quick_act.to_string() || parameters != vec![(String::from("words"), String::from("text"))] || steps != vec!["start"] {
        return Err(format!("the operation: want one text parameter and one start step declared by {quick_act}, got {quick:?}"));
    }
    // The agent kind the founding declared: its state attribute and first state.
    let agent = named(answer, "Agent")?;
    let record = field(agent, "record")?;
    if text(agent, "class_name")? != "agent" || text(record, "state")? != STATE.to_string() || text(record, "first")? != "active" {
        return Err(format!("the agent kind: want the founding's state {STATE} from active, got {agent:?}"));
    }
    Ok(())
}

/// A kind name no act of the wall declared is refused JG1529 by the units route, which asks the kinds the wall holds.
#[test]
fn connected_the_units_of_a_kind_nobody_declared_are_refused_jg1529() -> Result<(), String> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    let ask = Ask::signing(wall, format!("/v1/walls/{wall}/units?kind=Nothing"), Asked::Units.named(wall, "Nothing").map_err(shown)?);
    scene.client.get(&scene.server, &ask)?.refused(404, "JG1529", "the units of a kind nobody declared")
}

/// A read signed by another secret under the key's id is refused as every read is: JG411.
#[test]
fn enforced_a_read_of_the_kinds_with_a_bad_signature_is_refused_jg411() -> Result<(), String> {
    let scene = Scene::built()?;
    scene.client.forged(&scene.server, &kinds_of(scene.client.wall)?)?.refused(403, "JG411", "the kinds read with another secret")
}

/// A key of one wall reads nothing of another: JG405; a wall the front does not hold: JG1505.
#[test]
fn isolated_a_read_of_the_kinds_of_another_wall_is_refused_jg405() -> Result<(), String> {
    let scene = Scene::built()?;
    let other = Client::found(&scene.server)?;
    scene.client.get(&scene.server, &kinds_of(other.wall)?)?.refused(403, "JG405", "the kinds read in another wall")?;
    scene.client.get(&scene.server, &kinds_of(id::issue())?)?.refused(404, "JG1505", "the kinds read in a wall the front does not hold")
}

/// The contract names the route, its proof header and the answer's fields from the type the reply is written from.
#[test]
fn compatible_the_contract_shows_the_kinds_route_and_its_answer() -> Result<(), String> {
    let server = Server::start()?;
    let contract = server.send("GET", "/v1/contract", None, None)?;
    let routes = contract.body.get("routes").and_then(Value::as_array).ok_or_else(|| String::from("no routes"))?;
    let shown = routes.iter().find(|route| route.get("path").and_then(Value::as_str) == Some("/v1/walls/{wall}/kinds")).ok_or_else(|| format!("the contract names no kinds route: {routes:?}"))?;
    if shown.get("method").and_then(Value::as_str) != Some("GET") || shown.get("answer") != Some(&serve::kinds::KindsAnswer::schema()) || shown.get("header").is_none() {
        return Err(format!("the kinds route in the contract: want GET with a proof header and the answer's schema, got {shown:?}"));
    }
    Ok(())
}
