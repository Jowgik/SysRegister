//! An agent suspended, enabled and removed, and the read of its keys (docs/defects.md row 140). An agent acts and asks by its grants, so
//! taking it out of its grant nodes closes every signed route of the wall to it at once, not the acts alone, and joining it again opens
//! them; its key's end closes them to the key itself. Each step is one act of the wall, made through the acts route under its own grant.

use crate::setup::{Ask, Narrow, NOTE, Other, Reply, Server, body, text, with};
use action::operation::Operation;
use base::id::{self, Uuid};
use contract::place::{KeyIds, Place};
use contract::wire::{Asked, ProofBody, base64};
use engine::command::Written;
use serde_json::{Value, json};
use test_units::wall::{STATE, shown};
use trigger::claim::{Claim, Custom};
use trigger::key::OriginKey;

/// The node unit's code of an agent that holds no grant for what it asks.
const NOT_GRANTED: &str = "JG1032";

/// The trigger unit's code of a key that ended.
const KEY_ENDED: &str = "JG409";

/// The code of a unit the wall does not hold, or that the reader's grant does not reach.
const UNIT_UNKNOWN: &str = "JG1527";

/// The read of the wall's own path `route`, signed under `asked` over the request, as every operations route is.
fn asking(wall: Uuid, route: &str, asked: Asked) -> Result<Ask, String> {
    let path = format!("/v1/walls/{wall}/{route}");
    let hash = asked.request(wall, "GET", &path, &[]).map_err(shown)?;
    Ok(Ask::signing(wall, path, hash))
}

/// The read of the keys and the grants of `agent`.
fn keys_of(wall: Uuid, agent: Uuid) -> Result<Ask, String> {
    asking(wall, &format!("agents/{agent}/keys"), Asked::AgentKeys)
}

/// A proof by `agent`'s own key over `hash`, its claim naming `action`.
fn proof(agent: &Other, hash: [u8; 32], action: Uuid) -> Result<Value, String> {
    let place = Place::new(agent.wall, KeyIds::new(agent.origin, agent.key, agent.agent), action);
    let key = OriginKey::new(|named| place.key().named(named), &agent.secret).map_err(shown)?;
    let made = id::issue();
    let received = Claim::new(&key, |name| place.named(made, name), hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?;
    Ok(ProofBody::shown(&received))
}

/// A unit of the Agent kind started by `agent`'s own key: the act's reply.
fn starts(server: &Server, agent: &Other) -> Result<Reply, String> {
    let started = with(body("starts an agent of its own"), "starts", json!([{"kind": "Agent", "version": 1, "facts": [{"attribute": STATE.to_string(), "value": text("active"), "stance": "assert"}]}]))?.to_string();
    let hash = Written::hash_of(started.as_bytes()).map_err(shown)?;
    let signed = proof(agent, hash, Operation::Start.action().map_err(shown)?)?;
    server.send("POST", &format!("/v1/walls/{}/acts", agent.wall), None, Some(&json!({"body": started, "hash": base64(&hash), "proof": signed})))
}

/// A webhook endpoint asked for by `agent`'s own key: a signed request of the wall that writes and is no act.
fn webhook(server: &Server, agent: &Other) -> Result<Reply, String> {
    let (path, asked) = (format!("/v1/walls/{}/webhooks", agent.wall), json!({"url": "https://hooks.example/agent"}));
    let hash = Asked::Webhooks.request(agent.wall, "POST", &path, asked.to_string().as_bytes()).map_err(shown)?;
    server.send("POST", &path, Some(&proof(agent, hash, agent.action)?), Some(&asked))
}

/// Every route of the wall `agent`'s key may sign a read of, each refused with this status and code; and the webhook it asks for.
fn closed(server: &Server, agent: &Other, status: u16, code: &str, when: &str) -> Result<(), String> {
    let wall = agent.wall;
    let signed = [
        asking(wall, "acts", Asked::Acts)?,
        asking(wall, "acts/count", Asked::Acts)?,
        asking(wall, "deploys", Asked::Acts)?,
        asking(wall, "telemetry", Asked::Telemetry)?,
        asking(wall, "webhooks", Asked::Webhooks)?,
        asking(wall, "readiness-runs", Asked::ReadinessRuns)?,
        asking(wall, "exports/1", Asked::Exports)?,
        asking(wall, "units/count", Asked::UnitCounts)?,
        asking(wall, &format!("units?kind={NOTE}&limit=1"), Asked::UnitsPage)?,
        Ask::of(wall, "kinds", Asked::Kinds, wall)?,
        Ask::of(wall, "usage", Asked::Usage, wall)?,
        keys_of(wall, agent.agent)?,
    ];
    for ask in &signed {
        agent.get(server, ask)?.refused(status, code, &format!("a read {when}"))?;
    }
    webhook(server, agent)?.refused(status, code, &format!("a webhook {when}"))
}

/// The grants the answer lists, each its node, its operation's number and whether it is held.
fn grants(answer: &Value) -> Result<Vec<(String, i64, bool)>, String> {
    let listed = answer.get("grants").and_then(Value::as_array).ok_or_else(|| format!("no grants in {answer}"))?;
    listed
        .iter()
        .map(|grant| match (grant.get("node").and_then(Value::as_str), grant.get("operation").and_then(Value::as_i64), grant.get("held").and_then(Value::as_bool)) {
            (Some(node), Some(operation), Some(held)) => Ok((String::from(node), operation, held)),
            (_node, _operation, _held) => Err(format!("a grant is no node, operation and held in {answer}")),
        })
        .collect()
}

/// The keys the answer lists, each its id and whether it ended.
fn keys(answer: &Value) -> Result<Vec<(String, bool)>, String> {
    let listed = answer.get("keys").and_then(Value::as_array).ok_or_else(|| format!("no keys in {answer}"))?;
    listed.iter().map(|key| key.get("key").and_then(Value::as_str).map(|named| (String::from(named), key.get("ended").is_some())).ok_or_else(|| format!("a key with no id in {answer}"))).collect()
}

/// The second agent holds Start, its grant node and its key named by the read. The first agent takes it out of the node: its act is refused
/// and so is every signed route of the wall, though its key stands. Joined again, it starts a unit as before. Its key ended and the grant
/// taken back, every route refuses the key itself, and the read shows both ended, the history kept.
#[test]
fn enforced_an_agent_suspended_or_removed_loses_every_route_of_the_wall() -> Result<(), String> {
    let scene = Narrow::built()?;
    let (server, owner, agent) = (&scene.server, &scene.client, &scene.other);
    let wall = agent.wall;
    let first = owner.get(server, &keys_of(wall, agent.agent)?)?;
    let held = grants(first.answered("the second agent's keys")?)?;
    let [(node, operation, true)] = held.as_slice() else { return Err(format!("want one grant held, got {first:?}")) };
    if *operation != Operation::Start.number() || keys(&first.body)? != vec![(agent.key.to_string(), false)] {
        return Err(format!("want the grant of Start and the standing key {}, got {first:?}", agent.key));
    }
    let _before = starts(server, agent)?.applied("the second agent's act before it is suspended")?;
    let link = || json!([{"member": {"unit": agent.agent.to_string()}, "node": node}]);
    let leaves = |reason: &str| -> Result<Reply, String> { owner.act_body(server, &with(body(reason), "leaves", link())?, Operation::Leave) };

    let _suspended = leaves("suspends the agent")?.applied("the suspend")?;
    starts(server, agent)?.refused(409, NOT_GRANTED, "the suspended agent's act")?;
    closed(server, agent, 403, NOT_GRANTED, "of the suspended agent")?;
    let shown_suspended = owner.get(server, &keys_of(wall, agent.agent)?)?;
    if grants(shown_suspended.answered("the suspended agent's keys")?)? != vec![(node.clone(), *operation, false)] || keys(&shown_suspended.body)? != vec![(agent.key.to_string(), false)] {
        return Err(format!("want the grant taken back and the key standing, got {shown_suspended:?}"));
    }

    let _enabled = owner.act_body(server, &with(body("enables the agent"), "joins", link())?, Operation::Join)?.applied("the enable")?;
    let _again = starts(server, agent)?.applied("the act of the agent enabled again")?;

    let _left = leaves("removes the agent")?.applied("the removal's leave")?;
    let _ended = owner.act_body(server, &with(body("ends the agent's key"), "keys_ended", json!([agent.key.to_string()]))?, Operation::EndKey)?.applied("the removal's end of its key")?;
    starts(server, agent)?.refused(403, KEY_ENDED, "the removed agent's act")?;
    closed(server, agent, 403, KEY_ENDED, "of the removed agent")?;
    let shown_removed = owner.get(server, &keys_of(wall, agent.agent)?)?;
    if grants(shown_removed.answered("the removed agent's keys")?)? != vec![(node.clone(), *operation, false)] || keys(&shown_removed.body)? != vec![(agent.key.to_string(), true)] {
        return Err(format!("want the grant taken back and the key ended, got {shown_removed:?}"));
    }
    Ok(())
}

/// The read of an agent's keys is held to the reader's read grant: an agent the grant does not reach, started by the second agent, is
/// answered as one the wall never started, and an agent that holds no read grant reads nobody's keys.
#[test]
fn private_an_agents_keys_are_read_only_where_the_read_grant_reaches() -> Result<(), String> {
    let scene = Narrow::built()?;
    let wall = scene.client.wall;
    scene.client.get(&scene.server, &keys_of(wall, scene.second)?)?.refused(404, UNIT_UNKNOWN, "the keys of an agent the grant does not reach")?;
    scene.client.get(&scene.server, &keys_of(wall, id::issue())?)?.refused(404, UNIT_UNKNOWN, "the keys of an agent the wall never started")?;
    scene.other.get(&scene.server, &keys_of(wall, scene.other.agent)?)?.refused(403, NOT_GRANTED, "the keys read with no read grant")
}
