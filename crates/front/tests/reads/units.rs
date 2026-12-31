//! `GET /v1/walls/{wall}/units?kind={name}`: the units of a kind, each with the kind and the version it is pinned to.

use crate::setup::{Ask, NOTE, Scene, Server};
use base::id::Uuid;
use contract::wire::Asked;
use serde_json::Value;
use support::failure::Failure;

/// The read of the units of the kind `name`, the query as it is sent and the hash over the name it names.
fn units_of(wall: Uuid, query: &str, name: &str) -> Result<Ask, Failure> {
    Ok(Ask::signing(wall, format!("/v1/walls/{wall}/units?{query}"), Asked::Units.named(wall, name)?))
}

/// The (unit, kind, version) of each unit an answer lists, in its order.
fn listed(answer: &Value) -> Result<Vec<(String, String, i64)>, Failure> {
    let units = answer.get("units").and_then(Value::as_array).ok_or_else(|| Failure::missing("units", answer))?;
    units
        .iter()
        .map(|unit| {
            let text = |name: &'static str| unit.get(name).and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing(name, unit));
            Ok((text("unit")?, text("kind")?, unit.get("version").and_then(Value::as_i64).ok_or_else(|| Failure::missing("version", unit))?))
        })
        .collect()
}

/// The two notes, in the order they were started, and the three agents of the wall under the kind Agent.
#[test]
fn correct_the_units_of_a_kind_are_listed_with_their_kind_and_version() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    let notes = scene.client.get(&scene.server, &units_of(wall, &format!("kind={NOTE}"), NOTE)?)?;
    let want = vec![(scene.note.to_string(), String::from(NOTE), 2), (scene.later.to_string(), String::from(NOTE), 2)];
    if listed(notes.answered("the notes")?)? != want || notes.body.get("kind").and_then(Value::as_str) != Some(NOTE) {
        return Err(Failure::unequal("the notes and their kind", &(&want, NOTE), &notes));
    }
    let agents = scene.client.get(&scene.server, &units_of(wall, "kind=Agent", "Agent")?)?;
    let mut held: Vec<String> = listed(agents.answered("the agents")?)?.into_iter().map(|(unit, _kind, _version)| unit).collect();
    let mut wanted = vec![scene.client.agent.to_string(), scene.first.to_string(), scene.second.to_string()];
    held.sort();
    wanted.sort();
    if held != wanted {
        return Err(Failure::unequal("the agents", &wanted, &agents));
    }
    Ok(())
}

/// A name is read percent-decoded: `No%74e` is `Note`, and the claim signs the decoded name.
#[test]
fn correct_a_percent_encoded_name_is_the_name_it_encodes() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let notes = scene.client.get(&scene.server, &units_of(scene.client.wall, "kind=No%74e", NOTE)?)?;
    let units = listed(notes.answered("the notes by an encoded name")?)?;
    if units.len() == 2 { Ok(()) } else { Err(Failure::unequal("the number of notes by an encoded name", &2, &notes)) }
}

/// A read signed for one name is no read of another: the claim signs the name, so a changed query is a bad signature (JG411), and so is
/// another secret under the key's id.
#[test]
fn enforced_a_read_of_units_with_a_bad_signature_is_refused_jg411() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    scene.client.forged(&scene.server, &units_of(wall, &format!("kind={NOTE}"), NOTE)?)?.refused(403, "JG411", "the units read with another secret")?;
    scene.client.get(&scene.server, &units_of(wall, "kind=Agent", NOTE)?)?.refused(403, "JG411", "a read signed for Note and sent for Agent")
}

/// A key of one wall reads nothing of another: JG405; a wall the front does not hold: JG1505.
#[test]
fn isolated_a_read_of_the_units_of_another_wall_is_refused_jg405() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let other = crate::setup::Client::found(&scene.server)?;
    scene.client.get(&scene.server, &units_of(other.wall, &format!("kind={NOTE}"), NOTE)?)?.refused(403, "JG405", "the units read in another wall")?;
    scene.client.get(&scene.server, &units_of(base::id::issue(), &format!("kind={NOTE}"), NOTE)?)?.refused(404, "JG1505", "the units read in a wall the front does not hold")
}

/// A query that is not the kind's name, one name or another pair, is refused JG1526 before anything is read.
#[test]
fn correct_a_query_that_names_no_kind_is_refused_jg1526() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    for query in ["", "name=Note", "kind", "kind=No%7", "kind=No%zz", "kind=%ff"] {
        scene.client.get(&scene.server, &units_of(wall, query, NOTE)?)?.refused(400, "JG1526", &format!("the query {query:?}"))?;
    }
    Ok(())
}

/// The contract names the route, its proof header, its query and the answer's fields from the type the reply is written from.
#[test]
fn compatible_the_contract_shows_the_units_route_and_its_answer() -> Result<(), Failure> {
    let server = Server::start()?;
    let contract = server.send("GET", "/v1/contract", None, None)?;
    let routes = contract.body.get("routes").and_then(Value::as_array).ok_or_else(|| Failure::missing("list of routes", &contract.body))?;
    let shown = routes.iter().find(|route| route.get("path").and_then(Value::as_str) == Some("/v1/products/{product}/walls/{wall}/units")).ok_or_else(|| Failure::missing("units route", routes))?;
    if shown.get("method").and_then(Value::as_str) != Some("GET") || shown.get("answer") != Some(&contract::answer::UnitsAnswer::schema()) || shown.get("header").is_none() || shown.get("query").and_then(|query| query.get("kind")).is_none() {
        return Err(Failure::unequal("the units route in the contract", "GET with a proof header, a kind query and the answer's schema", shown));
    }
    Ok(())
}
