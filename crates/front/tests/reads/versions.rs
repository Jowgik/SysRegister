//! `GET /v1/walls/{wall}/units/{unit}/versions`: every version of a unit with its number, its transaction, its time and its facts.

use crate::setup::{Ask, Client, NOTE, Scene, Server};
use base::fact::FactValue;
use base::id::{self, Uuid};
use contract::wire::{Asked, base64};
use serde_json::Value;
use support::failure::Failure;

/// The read of the versions of `unit` asked of `wall`.
fn versions_of(wall: Uuid, unit: Uuid) -> Result<Ask, Failure> {
    Ask::of(wall, &format!("units/{unit}/versions"), Asked::Versions, unit)
}

fn list<'a>(value: &'a Value, name: &str) -> Result<&'a Vec<Value>, Failure> {
    value.get(name).and_then(Value::as_array).ok_or_else(|| Failure::missing("list", value).within(name))
}

/// The (attribute, value, stance) of each fact a version states, in its order.
fn stated(version: &Value) -> Result<Vec<(String, String, i64)>, Failure> {
    list(version, "facts")?
        .iter()
        .map(|fact| {
            let text = |name: &'static str| fact.get(name).and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing(name, fact));
            Ok((text("attribute")?, text("value")?, fact.get("stance").and_then(Value::as_i64).ok_or_else(|| Failure::missing("stance", fact))?))
        })
        .collect()
}

/// The text a fact holds, as the unit encodes it, in base64 as the wire shows it.
fn encoded(words: &str) -> Result<String, Failure> {
    Ok(base64(&FactValue::text(words)?.encode()))
}

/// The note's three versions: started with its state and its words, closed, its words stated again; the later note's one.
#[test]
fn correct_every_version_of_a_unit_is_read_with_its_transaction_time_and_facts() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let answer = scene.client.get(&scene.server, &versions_of(scene.client.wall, scene.note)?)?;
    let body = answer.answered("the note's versions")?;
    if body.get("unit").and_then(Value::as_str) != Some(scene.note.to_string().as_str()) || body.get("kind").and_then(Value::as_str) != Some(NOTE) || body.get("kind_version").and_then(Value::as_i64) != Some(1) {
        return Err(Failure::unequal("the note, its kind and its version", &(scene.note, NOTE, 1), body));
    }
    let versions = list(body, "versions")?;
    let numbers: Vec<Option<i64>> = versions.iter().map(|version| version.get("version").and_then(Value::as_i64)).collect();
    let transactions: Vec<Option<&str>> = versions.iter().map(|version| version.get("transaction").and_then(Value::as_str)).collect();
    let acts = scene.acts.map(|act| act.to_string());
    if numbers != vec![Some(1), Some(2), Some(3)] || transactions != acts.iter().map(|act| Some(act.as_str())).collect::<Vec<_>>() {
        return Err(Failure::unequal("the note's versions 1, 2 and 3 and the acts that made them", &acts, body));
    }
    let (state, fact) = (scene.state.to_string(), scene.fact.to_string());
    let want: [Vec<(String, String, i64)>; 3] = [
        vec![(state.as_str().to_owned(), encoded("open")?, 1), (fact.as_str().to_owned(), encoded("first words")?, 1)],
        vec![(state.as_str().to_owned(), encoded("closed")?, 1)],
        vec![(fact.as_str().to_owned(), encoded("second words")?, 1)],
    ];
    for (version, wanted) in versions.iter().zip(want) {
        let mut held = stated(version)?;
        let mut expected = wanted;
        held.sort();
        expected.sort();
        if held != expected {
            return Err(Failure::unequal("a version's facts", &expected, &held).within(version));
        }
    }
    let times: Vec<i64> = versions.iter().map(|version| version.get("time").and_then(Value::as_i64).ok_or_else(|| Failure::missing("time", version))).collect::<Result<_, _>>()?;
    if times.first().is_none_or(|first| *first <= 0) || times.windows(2).any(|pair| pair.first() > pair.get(1)) {
        return Err(Failure::unequal("the versions' times", "ascending after 1970", &times));
    }
    let later = scene.client.get(&scene.server, &versions_of(scene.client.wall, scene.later)?)?;
    let later = list(later.answered("the later note's versions")?, "versions")?;
    match later.as_slice() {
        [only] if stated(only)?.len() == 2 && only.get("version").and_then(Value::as_i64) == Some(1) => Ok(()),
        other => Err(Failure::unequal("the later note's versions", "one with two facts", &other)),
    }
}

/// A read signed by another secret under the key's id is refused as every read is: JG411.
#[test]
fn enforced_a_read_of_versions_with_a_bad_signature_is_refused_jg411() -> Result<(), Failure> {
    let scene = Scene::built()?;
    scene.client.forged(&scene.server, &versions_of(scene.client.wall, scene.note)?)?.refused(403, "JG411", "the versions read with another secret")
}

/// A key of one wall reads nothing of another: JG405; a wall the front does not hold: JG1505.
#[test]
fn isolated_a_read_of_the_versions_of_another_wall_is_refused_jg405() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let other = Client::found(&scene.server)?;
    scene.client.get(&scene.server, &versions_of(other.wall, scene.note)?)?.refused(403, "JG405", "the versions read in another wall")?;
    scene.client.get(&scene.server, &versions_of(id::issue(), scene.note)?)?.refused(404, "JG1505", "the versions read in a wall the front does not hold")
}

/// A unit id the wall never started, and a node's, are refused with the front's own code, JG1527.
#[test]
fn connected_an_unknown_unit_is_refused_jg1527() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    scene.client.get(&scene.server, &versions_of(wall, id::issue())?)?.refused(404, "JG1527", "a unit nobody started")?;
    scene.client.get(&scene.server, &versions_of(wall, scene.node)?)?.refused(404, "JG1527", "a node read as a unit")
}

/// The contract names the route, its proof header and the answer's fields from the type the reply is written from.
#[test]
fn compatible_the_contract_shows_the_versions_route_and_its_answer() -> Result<(), Failure> {
    let server = Server::start()?;
    let contract = server.send("GET", "/v1/contract", None, None)?;
    let routes = contract.body.get("routes").and_then(Value::as_array).ok_or_else(|| Failure::missing("list of routes", &contract.body))?;
    let shown = routes.iter().find(|route| route.get("path").and_then(Value::as_str) == Some("/v1/products/{product}/walls/{wall}/units/{unit}/versions")).ok_or_else(|| Failure::missing("versions route", routes))?;
    if shown.get("method").and_then(Value::as_str) != Some("GET") || shown.get("answer") != Some(&contract::answer::VersionsAnswer::schema()) || shown.get("header").is_none() {
        return Err(Failure::unequal("the versions route in the contract", "GET with a proof header and the answer's schema", shown));
    }
    Ok(())
}
