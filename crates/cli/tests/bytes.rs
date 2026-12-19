//! The bytes the engine writes for what the TypeScript SDK also writes (ADR 0005 sections 4 and 5; the SDK's byte check): a wall's
//! founding act signed by a key of a fixed secret and fixed ids. The test writes them, with the ids the engine issued while it made
//! them (the first agent's id and the transaction's), to the folder `JOWGIK_BYTES_DIR` names; the SDK's own test reads that file and
//! writes the same act from the same ids, and holds its bytes equal to these byte for byte. Nothing the SDK is held to is typed by hand:
//! the expected bytes are what this test's run wrote. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

use base::fact::FactType;
use base::id::Uuid;
use contract::founding::Founder;
use contract::place::{KeyIds, Place};
use contract::state::{self, STATE};
use contract::wire::base64;
use serde_json::json;
use std::path::PathBuf;
use record::value::{Permit, Sides};
use trigger::key::OriginKey;
use unit::access::Access;
use unit::agent::Agent;
use unit::membership::{Count, Direction, Membership};
use unit::operations::{Bound, Operation, ParameterType};
use unit::records::{Entity, Sensitivity, Stateful};
use unit::triggers::{Call, Due, Origin, Trigger};
use unit::transactions::{Effect, Transaction};

fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// The folder the run writes its files to, named by the environment: a run without it fails, naming the variable.
fn folder() -> Result<PathBuf, String> {
    std::env::var("JOWGIK_BYTES_DIR").map(PathBuf::from).map_err(|why| format!("JOWGIK_BYTES_DIR is not set ({why}): run these tests with sdk/typescript/scripts/test.sh"))
}

/// A fixed id: a version 7 id of a fixed time and the number `n`.
const fn fixed(n: u128) -> Uuid {
    Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0000 | n)
}

/// The secret of the fixed key: 32 bytes of 7.
const SECRET: [u8; 32] = [7; 32];

/// The body of a kind in the engine's stored encoding (`unit::shelf::Body::put`), as the bytes a declaration carries.
fn body_of<B: unit::shelf::Body>(body: &B) -> Vec<u8> {
    let mut out = Vec::new();
    body.put(&mut out);
    out
}

/// The stored bodies of the classes the SDK writes, for the inputs written beside each: the SDK reads the inputs, writes each body
/// from them and holds it equal to the engine's.
#[test]
fn the_kind_bodies_are_written_for_the_sdk_to_equal() -> Result<(), String> {
    let (state, other, third, measure) = (fixed(0x20), fixed(0x21), fixed(0x22), fixed(0x23));
    let agent = Agent::new(state, "active", Sensitivity::NotSensitive, Access::Open).map_err(shown)?.with(other, Sensitivity::Sensitive).map_err(shown)?.then("active", "retired").map_err(shown)?;
    let entity = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Closed)
        .map_err(shown)?
        .with(third, Sensitivity::Sensitive)
        .map_err(shown)?
        .with(other, Sensitivity::NotSensitive)
        .map_err(shown)?
        .then("open", "closed")
        .map_err(shown)?
        .then("open", "held")
        .map_err(shown)?
        .then("held", "closed")
        .map_err(shown)?
        .valued(Sides::declare(Permit::Allowed, Permit::Refused))
        .measuring(measure)
        .map_err(shown)?;
    let plain = Entity::new(state, "new", Sensitivity::Sensitive, Access::Open).map_err(shown)?;
    let transaction = Transaction::allowing(&[Effect::Membership, Effect::Value], &[(other, Sensitivity::NotSensitive), (state, Sensitivity::Sensitive)]).map_err(shown)?;
    let target = fixed(0x24);
    let membership = Membership::stating(state, Sensitivity::NotSensitive, Access::Open, &["open", "archived"], &["owner", "member"], Direction::Nested)
        .map_err(shown)?
        .fact(other, Sensitivity::Sensitive)
        .map_err(shown)?
        .rule("open", "owner", Count::at_least(1), Count::any())
        .map_err(shown)?
        .rule("open", "member", Count::between(0, 5).map_err(shown)?, Count::at_most(2))
        .map_err(shown)?
        .rule("archived", "owner", Count::any(), Count::any())
        .map_err(shown)?
        .rule("archived", "member", Count::any(), Count::any())
        .map_err(shown)?
        .declared()
        .map_err(shown)?
        .pairs_once()
        .no_duplicate_nodes();
    let call = Call::new("Open", 2, target, "label", &[("label", other), ("note", third)]).map_err(shown)?;
    let signed = Trigger::new(Origin::Signed).with(other, Sensitivity::Sensitive).map_err(shown)?;
    let scheduled = Trigger::new(Origin::scheduled("open", Due::period(1_000, 60).map_err(shown)?, call.clone()).map_err(shown)?);
    let by_fact = Trigger::new(Origin::scheduled("open", Due::fact(third), call.clone()).map_err(shown)?);
    let reacting = Trigger::new(Origin::reacting("closed", call.clone()).map_err(shown)?).with(third, Sensitivity::NotSensitive).map_err(shown)?;
    let sources = json!([{"parameter": "label", "attribute": other.to_string()}, {"parameter": "note", "attribute": third.to_string()}]);
    let calls = json!({"operation": "Open", "version": 2, "target": target.to_string(), "stated": "label", "sources": sources});
    // The engine's operations in their number order (Start 1, State 2, Retract 3, Join 4, ...): the crate that names them is not this one's.
    let numbered: Vec<_> = engine::grant::operations().collect();
    let (start, join) = (numbered.first().ok_or("no operation")?.clone(), numbered.get(3).ok_or("no fourth operation")?.clone());
    let marks = [(third, Sensitivity::NotSensitive), (other, Sensitivity::Sensitive)];
    let opening = Operation::declared(
        &[("label", ParameterType::Fact(FactType::Text)), ("amount", ParameterType::Fact(FactType::Amount)), ("owner", ParameterType::Unit(String::from("Account")))],
        start,
        vec![Bound::start("made", "Ledger", &[(other, "label")]).map_err(shown)?, Bound::path(measure, "amount", "owner", "made").map_err(shown)?],
        &marks,
    )
    .map_err(shown)?;
    let team = Operation::declared(
        &[("note", ParameterType::Fact(FactType::Text)), ("who", ParameterType::Unit(String::from("Account")))],
        join.clone(),
        vec![
            Bound::join_named("team", "Team", "who", &[], &[(other, "note")]).map_err(shown)?,
            Bound::state("who", &[(other, "note")]).map_err(shown)?,
            Bound::retract("who", &[(other, "note")]).map_err(shown)?,
            Bound::leave("who", "team").map_err(shown)?,
        ],
        &[],
    )
    .map_err(shown)?;
    let joining = Operation::declared(&[("tag", ParameterType::Fact(FactType::Text)), ("who", ParameterType::Unit(String::from("Account")))], join, vec![Bound::join("Team", "who", &[], &[(other, "tag")]).map_err(shown)?], &[]).map_err(shown)?;
    let operations = json!([
        {"class": "operation", "grant": "start", "parameters": [{"name": "label", "fact": "text"}, {"name": "amount", "fact": "amount"}, {"name": "owner", "unit": "Account"}],
         "steps": [{"start": {"unit": "made", "kind": "Ledger", "facts": [{"attribute": other.to_string(), "parameter": "label"}]}}, {"path": {"measure": measure.to_string(), "amount": "amount", "from": "owner", "to": "made"}}],
         "attributes": [{"attribute": third.to_string(), "mark": "not_sensitive"}, {"attribute": other.to_string(), "mark": "sensitive"}], "body": base64(&body_of(&opening))},
        {"class": "operation", "grant": "join", "parameters": [{"name": "note", "fact": "text"}, {"name": "who", "unit": "Account"}],
         "steps": [{"join": {"node": "team", "kind": "Team", "members": [{"value": "who"}], "facts": [{"attribute": other.to_string(), "parameter": "note"}]}},
                   {"state": {"unit": "who", "facts": [{"attribute": other.to_string(), "parameter": "note"}]}}, {"retract": {"unit": "who", "facts": [{"attribute": other.to_string(), "parameter": "note"}]}}, {"leave": {"unit": "who", "node": "team"}}],
         "attributes": [], "body": base64(&body_of(&team))},
        {"class": "operation", "grant": "join", "parameters": [{"name": "tag", "fact": "text"}, {"name": "who", "unit": "Account"}],
         "steps": [{"join": {"kind": "Team", "members": [{"value": "who"}], "facts": [{"attribute": other.to_string(), "parameter": "tag"}]}}], "attributes": [], "body": base64(&body_of(&joining))},
    ]);
    let written = json!([
        {"class": "membership", "access": "open", "state": state.to_string(), "mark": "not_sensitive", "node_states": [{"value": "open"}, {"value": "archived"}], "member_states": [{"value": "owner"}, {"value": "member"}], "direction": "nested", "pairs": "once", "duplicates": "refused",
         "attributes": [{"attribute": other.to_string(), "mark": "sensitive"}],
         "rules": [
            {"node_state": "open", "member_state": "owner", "per_node": {"low": 1}, "per_member": {"low": 0}},
            {"node_state": "open", "member_state": "member", "per_node": {"low": 0, "at_most": 5}, "per_member": {"low": 0, "at_most": 2}},
            {"node_state": "archived", "member_state": "owner", "per_node": {"low": 0}, "per_member": {"low": 0}},
            {"node_state": "archived", "member_state": "member", "per_node": {"low": 0}, "per_member": {"low": 0}}],
         "body": base64(&body_of(&membership))},
        {"class": "trigger", "origin": {"signed": true}, "attributes": [{"attribute": other.to_string(), "mark": "sensitive"}], "body": base64(&body_of(&signed))},
        {"class": "trigger", "origin": {"scheduled": {"follows": "open", "period": {"first": 1000, "every": 60}, "calls": calls}}, "attributes": [], "body": base64(&body_of(&scheduled))},
        {"class": "trigger", "origin": {"scheduled": {"follows": "open", "fact": third.to_string(), "calls": calls}}, "attributes": [], "body": base64(&body_of(&by_fact))},
        {"class": "trigger", "origin": {"reacting": {"follows": "closed", "calls": calls}}, "attributes": [{"attribute": third.to_string(), "mark": "not_sensitive"}], "body": base64(&body_of(&reacting))},
        {"class": "agent", "access": "open", "state": state.to_string(), "first": "active", "mark": "not_sensitive", "attributes": [{"attribute": other.to_string(), "mark": "sensitive"}], "steps": [{"from": "active", "to": "retired"}], "body": base64(&body_of(&agent))},
        {"class": "entity", "access": "closed", "state": state.to_string(), "first": "open", "mark": "not_sensitive", "attributes": [{"attribute": third.to_string(), "mark": "sensitive"}, {"attribute": other.to_string(), "mark": "not_sensitive"}], "steps": [{"from": "open", "to": "closed"}, {"from": "open", "to": "held"}, {"from": "held", "to": "closed"}], "valued": {"measures": [{"value": measure.to_string()}], "owe": true, "hold": false}, "body": base64(&body_of(&entity))},
        {"class": "entity", "access": "open", "state": state.to_string(), "first": "new", "mark": "sensitive", "attributes": [], "steps": [], "valued": {"undeclared": true}, "body": base64(&body_of(&plain))},
        {"class": "transaction", "effects": [{"value": "membership"}, {"value": "value"}], "attributes": [{"attribute": other.to_string(), "mark": "not_sensitive"}, {"attribute": state.to_string(), "mark": "sensitive"}], "body": base64(&body_of(&transaction))},
    ]);
    std::fs::write(folder()?.join("operations.json"), operations.to_string()).map_err(shown)?;
    std::fs::write(folder()?.join("bodies.json"), written.to_string()).map_err(shown)
}

/// The founding act of a fixed wall, signed by the fixed key under fixed ids, as `jowgik found` makes it (crates/cli/src/lib.rs).
#[test]
fn the_founding_act_is_written_for_the_sdk_to_equal() -> Result<(), String> {
    let (wall, origin, key_id, action, claim) = (fixed(0x10), fixed(0x11), fixed(0x12), fixed(0x13), fixed(0x14));
    let founder = Founder::of(wall).map_err(shown)?;
    let agent = founder.agent();
    let place = Place::new(wall, KeyIds::new(origin, key_id, agent), action);
    let ids = place.key();
    let key = OriginKey::new(|named| ids.named(named), &SECRET).map_err(shown)?;
    let signer = place.signer(key, claim).map_err(shown)?;
    let declarations = [state::declared(STATE).map_err(shown)?];
    let command = founder.command(signer, "founds the wall", &declarations).map_err(shown)?;
    let bytes = command.encode().map_err(shown)?;
    let public = OriginKey::public_of(&SECRET).map_err(shown)?;
    let written = json!({
        "wall": wall.to_string(),
        "origin": origin.to_string(),
        "key": key_id.to_string(),
        "action": action.to_string(),
        "claim": claim.to_string(),
        "agent": agent.to_string(),
        "transaction": command.transaction().to_string(),
        "reason": "founds the wall",
        "secret": base64(&SECRET),
        "public": base64(&public),
        "command": base64(&bytes),
    });
    std::fs::write(folder()?.join("founding.json"), written.to_string()).map_err(shown)
}
