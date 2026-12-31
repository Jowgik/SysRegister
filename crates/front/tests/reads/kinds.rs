//! `GET /v1/walls/{wall}/kinds`: each kind version in force with its class, name, version, body and declaring transaction.

use crate::setup::{Ask, CIRCLE, Client, NOTE, QUICK, Scene, Server};
use base::id::{self, Uuid};
use contract::wire::Asked;
use serde_json::Value;
use support::failure::Failure;
use test_units::wall::STATE;

/// The read of the kinds of `wall`.
fn kinds_of(wall: Uuid) -> Result<Ask, Failure> {
    Ask::of(wall, "kinds", Asked::Kinds, wall)
}

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, Failure> {
    value.get(name).ok_or_else(|| Failure::missing("field", value).within(name))
}

fn text<'a>(value: &'a Value, name: &str) -> Result<&'a str, Failure> {
    field(value, name)?.as_str().ok_or_else(|| Failure::missing("text", value).within(name))
}

fn list<'a>(value: &'a Value, name: &str) -> Result<&'a Vec<Value>, Failure> {
    field(value, name)?.as_array().ok_or_else(|| Failure::missing("list", value).within(name))
}

/// The kind of this name an answer lists, each name once.
fn named<'a>(answer: &'a Value, name: &str) -> Result<&'a Value, Failure> {
    let mut held = list(answer, "kinds")?.iter().filter(|kind| kind.get("name").and_then(Value::as_str) == Some(name));
    match (held.next(), held.next()) {
        (Some(kind), None) => Ok(kind),
        (Some(_first), Some(_second)) => Err(Failure::unequal("the times a kind is listed", &1, answer).within(name)),
        (None, _none) => Err(Failure::missing("kind", answer).within(name)),
    }
}

/// The wall's four kinds at the version in force: Agent from the founding, Note at its second version, Circle and the operation Quick note.
#[test]
fn correct_each_kind_in_force_is_read_with_its_class_version_body_and_declaring_transaction() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let shown = scene.client.get(&scene.server, &kinds_of(scene.client.wall)?)?;
    let answer = shown.answered("the kinds")?;
    if text(answer, "wall")? != scene.client.wall.to_string() || list(answer, "kinds")?.len() != 4 {
        return Err(Failure::unequal("the number of the wall's kinds", &(4, scene.client.wall), answer));
    }
    let [_note_one, circle_act, note_act, quick_act] = scene.declared;
    // The note: its second version only, entity class, declared by the old-form act, its fact sensitive and its state not.
    let note = named(answer, NOTE)?;
    if field(note, "version")?.as_i64() != Some(2) || text(note, "class_name")? != "entity" || text(note, "transaction")? != note_act.to_string() || text(note, "carried")? != "moved" {
        return Err(Failure::unequal("the version, the class and the declaring act of the note in force", &(2, "entity", note_act), note));
    }
    let marks: Vec<(String, bool)> = list(note, "facts")?.iter().map(|fact| Ok((text(fact, "attribute")?.to_owned(), field(fact, "sensitive")?.as_bool().ok_or_else(|| Failure::missing("flag of a sensitive fact", fact))?))).collect::<Result<_, Failure>>()?;
    let mut wanted = vec![(scene.state.to_string(), false), (scene.fact.to_string(), true)];
    let mut held = marks;
    held.sort();
    wanted.sort();
    if held != wanted {
        return Err(Failure::unequal("the note's facts", &wanted, &held));
    }
    let record = field(note, "record")?;
    let steps: Vec<(String, String)> = list(record, "steps")?.iter().map(|step| Ok((text(step, "from")?.to_owned(), text(step, "to")?.to_owned()))).collect::<Result<_, Failure>>()?;
    if text(record, "state")? != scene.state.to_string() || text(record, "first")? != "open" || text(record, "access")? != "open" || steps != vec![(String::from("closed"), String::from("open")), (String::from("open"), String::from("closed"))] {
        return Err(Failure::unequal("the note's state from open, closed and open stepping both ways", &scene.state, record));
    }
    let rules = list(record, "rules")?;
    match rules.as_slice() {
        [rule] if text(rule, "operator")? == "not_equal" && text(rule, "left")?.contains(&scene.fact.to_string()) && text(rule, "right")?.contains("forbidden") && field(rule, "reads_time")?.as_bool() == Some(false) => {}
        other => return Err(Failure::unequal("the note's rules, a fact not equal to forbidden", &scene.fact, &other)),
    }
    // The circle: a membership kind, declared by its own act, its state attribute and access read.
    let circle = named(answer, CIRCLE)?;
    let node_body = field(circle, "node")?;
    if text(circle, "class_name")? != "membership" || text(circle, "transaction")? != circle_act.to_string() || text(node_body, "access")? != "open" || field(circle, "record").is_ok() {
        return Err(Failure::unequal("the circle, a membership with a node body, and its declaring act", &circle_act, circle));
    }
    // The operation: one fact parameter and one step.
    let quick = named(answer, QUICK)?;
    let operation = field(quick, "operation")?;
    let parameters: Vec<(String, String)> = list(operation, "parameters")?.iter().map(|each| Ok((text(each, "name")?.to_owned(), text(each, "holds")?.to_owned()))).collect::<Result<_, Failure>>()?;
    let steps: Vec<&str> = list(operation, "expansion")?.iter().map(|step| text(step, "step")).collect::<Result<_, Failure>>()?;
    if text(quick, "class_name")? != "operation" || text(quick, "transaction")? != quick_act.to_string() || parameters != vec![(String::from("words"), String::from("text"))] || steps != vec!["start"] {
        return Err(Failure::unequal("the operation, one text parameter and one start step, and its declaring act", &quick_act, quick));
    }
    // The agent kind the founding declared: its state attribute and first state.
    let agent = named(answer, "Agent")?;
    let record = field(agent, "record")?;
    if text(agent, "class_name")? != "agent" || text(record, "state")? != STATE.to_string() || text(record, "first")? != "active" {
        return Err(Failure::unequal("the agent kind's state, from active", &STATE, agent));
    }
    Ok(())
}

/// A kind name no act of the wall declared is refused JG1529 by the units route, which asks the kinds the wall holds.
#[test]
fn connected_the_units_of_a_kind_nobody_declared_are_refused_jg1529() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    let ask = Ask::signing(wall, format!("/v1/walls/{wall}/units?kind=Nothing"), Asked::Units.named(wall, "Nothing")?);
    scene.client.get(&scene.server, &ask)?.refused(404, "JG1529", "the units of a kind nobody declared")
}

/// A read signed by another secret under the key's id is refused as every read is: JG411.
#[test]
fn enforced_a_read_of_the_kinds_with_a_bad_signature_is_refused_jg411() -> Result<(), Failure> {
    let scene = Scene::built()?;
    scene.client.forged(&scene.server, &kinds_of(scene.client.wall)?)?.refused(403, "JG411", "the kinds read with another secret")
}

/// A key of one wall reads nothing of another: JG405; a wall the front does not hold: JG1505.
#[test]
fn isolated_a_read_of_the_kinds_of_another_wall_is_refused_jg405() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let other = Client::found(&scene.server)?;
    scene.client.get(&scene.server, &kinds_of(other.wall)?)?.refused(403, "JG405", "the kinds read in another wall")?;
    scene.client.get(&scene.server, &kinds_of(id::issue())?)?.refused(404, "JG1505", "the kinds read in a wall the front does not hold")
}

/// The contract names the route, its proof header and the answer's fields from the type the reply is written from.
#[test]
fn compatible_the_contract_shows_the_kinds_route_and_its_answer() -> Result<(), Failure> {
    let server = Server::start()?;
    let contract = server.send("GET", "/v1/contract", None, None)?;
    let routes = contract.body.get("routes").and_then(Value::as_array).ok_or_else(|| Failure::missing("list of routes", &contract.body))?;
    let shown = routes.iter().find(|route| route.get("path").and_then(Value::as_str) == Some("/v1/products/{product}/walls/{wall}/kinds")).ok_or_else(|| Failure::missing("kinds route", routes))?;
    if shown.get("method").and_then(Value::as_str) != Some("GET") || shown.get("answer") != Some(&serve::kinds::KindsAnswer::schema()) || shown.get("header").is_none() {
        return Err(Failure::unequal("the kinds route in the contract", "GET with a proof header and the answer's schema", shown));
    }
    Ok(())
}
