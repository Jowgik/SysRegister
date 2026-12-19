//! `GET /v1/walls/{wall}/nodes/{node}/members`: the members of a node with their join and leave rows.

use crate::setup::{Ask, CIRCLE, Client, Scene, Server};
use base::id::{self, Uuid};
use contract::wire::Asked;
use serde_json::Value;

/// The read of the members of `node` asked of `wall`.
fn members_of(wall: Uuid, node: Uuid) -> Result<Ask, String> {
    Ask::of(wall, &format!("nodes/{node}/members"), Asked::Members, node)
}

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, String> {
    value.get(name).ok_or_else(|| format!("no {name} in {value:?}"))
}

fn list<'a>(value: &'a Value, name: &str) -> Result<&'a Vec<Value>, String> {
    field(value, name)?.as_array().ok_or_else(|| format!("{name} is no list in {value:?}"))
}

/// The members of the node the scene made: the first joined with the node and stays, the second joined and left.
#[test]
fn correct_the_members_of_a_node_are_read_with_their_join_and_leave_rows() -> Result<(), String> {
    let scene = Scene::built()?;
    let asked = scene.client.get(&scene.server, &members_of(scene.client.wall, scene.node)?)?;
    let answer = asked.answered("the members of the node")?;
    if field(answer, "node")?.as_str() != Some(scene.node.to_string().as_str()) || field(answer, "kind")?.as_str() != Some(CIRCLE) || field(answer, "version")?.as_i64() != Some(1) {
        return Err(format!("the node's own words: want {} of {CIRCLE} 1, got {answer:?}", scene.node));
    }
    let members = list(answer, "members")?;
    let of = |unit: base::id::Uuid| members.iter().find(|member| member.get("member").and_then(Value::as_str) == Some(unit.to_string().as_str())).ok_or_else(|| format!("{unit} is no member in {answer:?}"));
    let (first, second) = (of(scene.first)?, of(scene.second)?);
    if members.len() != 2 || field(first, "atom")?.as_str() != Some("record") || field(first, "current")?.as_bool() != Some(true) || field(second, "current")?.as_bool() != Some(false) {
        return Err(format!("the two members: want the first current and the second gone, got {answer:?}"));
    }
    let rows = |member: &Value| -> Result<Vec<(bool, i64, i64)>, String> {
        list(member, "changes")?
            .iter()
            .map(|row| Ok((field(row, "joined")?.as_bool().ok_or("joined is no flag")?, field(row, "sequence")?.as_i64().ok_or("sequence is no number")?, field(row, "count_after")?.as_i64().ok_or("count_after is no number")?)))
            .collect::<Result<_, String>>()
    };
    if rows(first)? != vec![(true, 1, 1)] || rows(second)? != vec![(true, 1, 2), (false, 2, 1)] {
        return Err(format!("the rows: want the first joined once and the second joined then left, got {answer:?}"));
    }
    let times = list(second, "changes")?.iter().map(|row| field(row, "time")?.as_i64().ok_or_else(|| String::from("time is no number"))).collect::<Result<Vec<_>, _>>()?;
    match times.as_slice() {
        [joined, left] if *joined > 0 && joined <= left => Ok(()),
        other => Err(format!("the second member's row times: want ascending and after 1970, got {other:?}")),
    }
}

/// A read signed by another secret under the key's id is refused as every read is: JG411.
#[test]
fn enforced_a_read_of_the_members_with_a_bad_signature_is_refused_jg411() -> Result<(), String> {
    let scene = Scene::built()?;
    scene.client.forged(&scene.server, &members_of(scene.client.wall, scene.node)?)?.refused(403, "JG411", "the members read with another secret")
}

/// A key of one wall reads nothing of another: JG405 on a sandbox key reading a second wall.
#[test]
fn isolated_a_read_of_the_members_of_another_wall_is_refused_jg405() -> Result<(), String> {
    let scene = Scene::built()?;
    let other = Client::found(&scene.server)?;
    scene.client.get(&scene.server, &members_of(other.wall, scene.node)?)?.refused(403, "JG405", "the members read in another wall")
}

/// A node id the wall never made is refused with the front's own code, JG1525; a wall the front does not hold, JG1505.
#[test]
fn connected_an_unknown_node_is_refused_jg1525_and_an_unknown_wall_jg1505() -> Result<(), String> {
    let scene = Scene::built()?;
    let unknown = id::issue();
    scene.client.get(&scene.server, &members_of(scene.client.wall, unknown)?)?.refused(404, "JG1525", "a node nobody began")?;
    let nowhere = id::issue();
    scene.client.get(&scene.server, &members_of(nowhere, scene.node)?)?.refused(404, "JG1505", "a wall the front does not hold")
}

/// A unit is no node: the unit the node's first member names is refused as an unknown node.
#[test]
fn connected_a_unit_is_no_node_jg1525() -> Result<(), String> {
    let scene = Scene::built()?;
    scene.client.get(&scene.server, &members_of(scene.client.wall, scene.first)?)?.refused(404, "JG1525", "a unit read as a node")
}

/// The contract names the route, its proof header and the answer's fields, from the type the reply is written from.
#[test]
fn compatible_the_contract_shows_the_members_route_and_its_answer() -> Result<(), String> {
    let server = Server::start()?;
    let contract = server.send("GET", "/v1/contract", None, None)?;
    let routes = contract.body.get("routes").and_then(Value::as_array).ok_or_else(|| String::from("no routes"))?;
    let shown = routes
        .iter()
        .find(|route| route.get("path").and_then(Value::as_str) == Some("/v1/walls/{wall}/nodes/{node}/members"))
        .ok_or_else(|| format!("the contract names no members route: {routes:?}"))?;
    if contract.body.get("version").and_then(Value::as_i64) != Some(contract::CONTRACT_VERSION) || shown.get("method").and_then(Value::as_str) != Some("GET") || shown.get("answer") != Some(&contract::answer::MembersAnswer::schema()) || shown.get("header").is_none() {
        return Err(format!("the members route in the contract: want GET with a proof header and the answer's schema, got {shown:?}"));
    }
    Ok(())
}
