//! `GET /v1/walls/{wall}/units/{unit}/nodes`: the nodes a unit is in, the reverse of a node's members (defects.md row 139), and the time
//! each listed unit was started.

use crate::asked::{field, list, request, text, texts};
use crate::setup::{Ask, CIRCLE, NOTE, Narrow, Scene, Server};
use base::id::{self, Uuid};
use contract::wire::Asked;
use serde_json::Value;
use support::failure::Failure;

/// The read of the nodes of `unit` on `wall`, with the query `query`.
fn nodes_of(wall: Uuid, unit: Uuid, query: &str) -> Result<Ask, Failure> {
    request(wall, &format!("units/{unit}/nodes{query}"), Asked::UnitNodes)
}

/// The member that stayed stands in the node and the one that left does not, each by its last row, with the node's kind.
#[test]
fn correct_a_units_nodes_are_read_by_the_units_last_row_of_each() -> Result<(), Failure> {
    let scene = Scene::built()?;
    for (unit, joined, sequence) in [(scene.first, true, 1), (scene.second, false, 2)] {
        let read = scene.client.get(&scene.server, &nodes_of(scene.client.wall, unit, "")?)?;
        let answer = read.answered("the nodes of a unit")?;
        let circles: Vec<&Value> = list(answer, "nodes")?.iter().filter(|node| node.get("kind").and_then(Value::as_str) == Some(CIRCLE)).collect();
        match circles.as_slice() {
            [node] if text(node, "node")? == scene.node.to_string() && field(node, "joined")?.as_bool() == Some(joined) && field(node, "sequence")?.as_i64() == Some(sequence) && field(node, "time")?.as_i64().is_some_and(|time| time > 0) => {}
            other => return Err(Failure::unequal("the node, whether joined, and the row", &(scene.node, joined, sequence), &other).within(&unit)),
        }
    }
    Ok(())
}

/// The first agent holds every grant of the wall, each a node: read one at a time, the pages hold each node once, in the order of their
/// ids, and together what one page of them all holds.
#[test]
fn correct_a_units_nodes_are_read_a_page_at_a_time_each_once() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let (wall, agent) = (scene.client.wall, scene.client.agent);
    let whole = scene.client.get(&scene.server, &nodes_of(wall, agent, "")?)?;
    let want = texts(list(whole.answered("the agent's nodes")?, "nodes")?, "node")?;
    let mut paged: Vec<String> = Vec::new();
    let mut query = String::from("?limit=1");
    for _page in 0..=want.len() {
        let read = scene.client.get(&scene.server, &nodes_of(wall, agent, &query)?)?;
        let answer = read.answered("a page of the agent's nodes")?;
        paged.extend(texts(list(answer, "nodes")?, "node")?);
        let next = text(answer, "next")?;
        if next.is_empty() {
            break;
        }
        query = format!("?limit=1&after={next}");
    }
    if want.len() > 1 && want.is_sorted() && paged == want { Ok(()) } else { Err(Failure::unequal("the nodes in the order of their ids, a page each", &want, &paged)) }
}

/// A unit nobody started, a page that is no page, a key of another wall, and a unit a narrow grant does not reach are each refused.
#[test]
fn enforced_a_units_nodes_are_refused_outside_the_readers_reach() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    scene.client.get(&scene.server, &nodes_of(wall, id::issue(), "")?)?.refused(404, "JG1527", "the nodes of a unit nobody started")?;
    for (query, code) in [("?limit=0", "JG1564"), ("?limit=101", "JG1564"), ("?after=here", "JG1565"), ("?kind=Note", "JG1563")] {
        scene.client.get(&scene.server, &nodes_of(wall, scene.first, query)?)?.refused(400, code, &format!("the nodes asked {query}"))?;
    }
    scene.client.forged(&scene.server, &nodes_of(wall, scene.first, "")?)?.refused(403, "JG411", "the nodes read with another secret")?;
    let narrow = Narrow::built()?;
    let _own = narrow.client.get(&narrow.server, &nodes_of(narrow.client.wall, narrow.first, "")?)?.answered("the nodes of the reader's own unit")?;
    narrow.client.get(&narrow.server, &nodes_of(narrow.client.wall, narrow.second, "")?)?.refused(403, "JG1032", "the nodes of another agent's unit")
}

/// Each note listed whole and in pages carries the time of the act that started it, which its outcome holds.
#[test]
fn correct_a_listed_unit_carries_the_time_of_the_act_that_started_it() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    let [began, _closed, _stated] = scene.acts;
    let outcome = scene.client.get(&scene.server, &Ask::of(wall, &format!("outcomes/{began}"), Asked::Outcome, began)?)?;
    let time = field(outcome.answered("the outcome of the starts")?, "time")?.clone();
    let whole = Ask::signing(wall, format!("/v1/walls/{wall}/units?kind={NOTE}"), Asked::Units.named(wall, NOTE)?);
    for ask in [whole, request(wall, &format!("units?kind={NOTE}&limit=10"), Asked::UnitsPage)?] {
        let read = scene.client.get(&scene.server, &ask)?;
        let units = list(read.answered("the notes")?, "units")?;
        if units.len() != 2 || units.iter().any(|unit| unit.get("startedAt") != Some(&time)) {
            return Err(Failure::unequal("the two notes and the time they started", &(2, &time), &units));
        }
    }
    Ok(())
}

/// The contract names the route, its proof header, its query and the answer's fields from the type the reply is written from.
#[test]
fn compatible_the_contract_shows_the_nodes_route_and_its_answer() -> Result<(), Failure> {
    let server = Server::start()?;
    let contract = server.send("GET", "/v1/contract", None, None)?;
    let shown_route = list(&contract.body, "routes")?.iter().find(|route| route.get("path").and_then(Value::as_str) == Some("/v1/products/{product}/walls/{wall}/units/{unit}/nodes")).ok_or_else(|| Failure::missing("nodes route of a unit", &contract.body))?;
    if text(shown_route, "method")? == "GET" && shown_route.get("answer") == Some(&contract::answer::UnitNodesAnswer::schema()) && shown_route.get("header").is_some() && shown_route.get("query").is_some() {
        Ok(())
    } else {
        Err(Failure::unequal("the nodes route in the contract", "GET with a proof header, a query and the answer's schema", shown_route))
    }
}
