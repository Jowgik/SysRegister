//! The bytes the engine writes for what the TypeScript SDK also writes (ADR 0005 sections 4 and 5; the SDK's byte check): a wall's
//! founding act signed by a key of a fixed secret and fixed ids. The test writes them, with the ids the engine issued while it made
//! them (the first agent's id and the transaction's), to the folder `JOWGIK_BYTES_DIR` names; the SDK's own test reads that file and
//! writes the same act from the same ids, and holds its bytes equal to these byte for byte. Nothing the SDK is held to is typed by hand:
//! the expected bytes are what this test's run wrote. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use base::fact::FactType;
use base::id::Uuid;
use contract::founding::Founder;
use contract::place::{KeyIds, Place};
use contract::state::{self, STATE};
use contract::wire::base64;
use serde_json::json;
use std::path::PathBuf;
use record::value::{Permit, Sides};
use support::failure::Failure;
use trigger::key::OriginKey;
use unit::access::Access;
use unit::agent::Agent;
use unit::membership::{Count, Direction, Membership};
use unit::operations::{Bound, Operation, ParameterType};
use unit::records::{Entity, Sensitivity, Stateful};
use unit::triggers::{Call, Due, Origin, Trigger};
use unit::transactions::{Effect, Transaction};

/// The folder the run writes its files to, named by the environment: a run without it fails, naming the variable, which
/// sdk/typescript/scripts/test.sh sets.
fn folder() -> Result<PathBuf, Failure> {
    std::env::var("JOWGIK_BYTES_DIR").map(PathBuf::from).map_err(|why| Failure::variable("JOWGIK_BYTES_DIR", why))
}

/// `written` in the file `name` of that folder.
fn write(name: &str, written: &serde_json::Value) -> Result<(), Failure> {
    let file = folder()?.join(name);
    std::fs::write(&file, written.to_string()).map_err(|why| Failure::file(&file, why))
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
fn the_kind_bodies_are_written_for_the_sdk_to_equal() -> Result<(), Failure> {
    let (state, other, third, measure) = (fixed(0x20), fixed(0x21), fixed(0x22), fixed(0x23));
    let agent = Agent::new(state, "active", Sensitivity::NotSensitive, Access::Open)?.with(other, Sensitivity::Sensitive)?.then("active", "retired")?;
    let entity = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Closed)?
        .with(third, Sensitivity::Sensitive)?
        .with(other, Sensitivity::NotSensitive)?
        .then("open", "closed")?
        .then("open", "held")?
        .then("held", "closed")?
        .valued(Sides::declare(Permit::Allowed, Permit::Refused))
        .measuring(measure)?;
    let plain = Entity::new(state, "new", Sensitivity::Sensitive, Access::Open)?;
    let transaction = Transaction::allowing(&[Effect::Membership, Effect::Value], &[(other, Sensitivity::NotSensitive), (state, Sensitivity::Sensitive)])?;
    let target = fixed(0x24);
    // The flat kind declared beside the nested one, the kind of its inner node.
    let crew = Membership::stating(state, Sensitivity::NotSensitive, Access::Open, &["open"], &["member"], Direction::Flat)?
        .rule("open", "member", Count::any(), Count::any())?
        .declared()?;
    let membership = Membership::stating(state, Sensitivity::NotSensitive, Access::Open, &["open", "archived"], &["owner", "member"], Direction::Nested(String::from("Crew")))?
        .fact(other, Sensitivity::Sensitive)?
        .rule("open", "owner", Count::at_least(1), Count::any())?
        .rule("open", "member", Count::between(0, 5)?, Count::at_most(2))?
        .rule("archived", "owner", Count::any(), Count::any())?
        .rule("archived", "member", Count::any(), Count::any())?
        .declared()?
        .pairs_once()
        .no_duplicate_nodes();
    let call = Call::new("Open", 2, target, "label", &[("label", other), ("note", third)])?;
    let signed = Trigger::new(Origin::Signed).with(other, Sensitivity::Sensitive)?;
    let scheduled = Trigger::new(Origin::scheduled("open", Due::period(1_000, 60)?, call.clone())?);
    let by_fact = Trigger::new(Origin::scheduled("open", Due::fact(third), call.clone())?);
    let reacting = Trigger::new(Origin::reacting("closed", call.clone())?).with(third, Sensitivity::NotSensitive)?;
    let sources = json!([{"parameter": "label", "attribute": other.to_string()}, {"parameter": "note", "attribute": third.to_string()}]);
    let calls = json!({"operation": "Open", "version": 2_i64, "target": target.to_string(), "stated": "label", "sources": sources});
    // The engine's operations in their number order (Start 1, State 2, Retract 3, Join 4, ...): the crate that names them is not this one's.
    let numbered: Vec<_> = engine::grant::operations().collect();
    let (start, join) = (numbered.first().ok_or_else(|| Failure::missing("first operation", &numbered))?.clone(), numbered.get(3).ok_or_else(|| Failure::missing("fourth operation", &numbered))?.clone());
    let marks = [(third, Sensitivity::NotSensitive), (other, Sensitivity::Sensitive)];
    let opening = Operation::declared(
        &[("label", ParameterType::Fact(FactType::Text)), ("amount", ParameterType::Fact(FactType::Amount)), ("owner", ParameterType::Unit(String::from("Account")))],
        start,
        vec![Bound::start("made", "Ledger", &[(other, "label")])?, Bound::path(measure, "amount", "owner", "made")?],
        &marks,
    )?;
    let team = Operation::declared(
        &[("note", ParameterType::Fact(FactType::Text)), ("who", ParameterType::Unit(String::from("Account")))],
        join.clone(),
        vec![
            Bound::join_named("team", "Team", "who", &[], &[(other, "note")])?,
            Bound::state("who", &[(other, "note")])?,
            Bound::retract("who", &[(other, "note")])?,
            Bound::leave("who", "team")?,
        ],
        &[],
    )?;
    let joining = Operation::declared(&[("tag", ParameterType::Fact(FactType::Text)), ("who", ParameterType::Unit(String::from("Account")))], join, vec![Bound::join("Team", "who", &[], &[(other, "tag")])?], &[])?;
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
        {"class": "membership", "access": "open", "state": state.to_string(), "mark": "not_sensitive", "node_states": [{"value": "open"}, {"value": "archived"}], "member_states": [{"value": "owner"}, {"value": "member"}], "direction": "nested", "inner": "Crew", "pairs": "once", "duplicates": "refused",
         "attributes": [{"attribute": other.to_string(), "mark": "sensitive"}],
         "rules": [
            {"node_state": "open", "member_state": "owner", "per_node": {"low": 1_i64}, "per_member": {"low": 0_i64}},
            {"node_state": "open", "member_state": "member", "per_node": {"low": 0_i64, "at_most": 5_i64}, "per_member": {"low": 0_i64, "at_most": 2_i64}},
            {"node_state": "archived", "member_state": "owner", "per_node": {"low": 0_i64}, "per_member": {"low": 0_i64}},
            {"node_state": "archived", "member_state": "member", "per_node": {"low": 0_i64}, "per_member": {"low": 0_i64}}],
         "body": base64(&body_of(&membership))},
        {"class": "membership", "access": "open", "state": state.to_string(), "mark": "not_sensitive", "node_states": [{"value": "open"}], "member_states": [{"value": "member"}], "direction": "flat", "pairs": "any", "duplicates": "allowed",
         "attributes": [],
         "rules": [{"node_state": "open", "member_state": "member", "per_node": {"low": 0_i64}, "per_member": {"low": 0_i64}}],
         "body": base64(&body_of(&crew))},
        {"class": "trigger", "origin": {"signed": true}, "attributes": [{"attribute": other.to_string(), "mark": "sensitive"}], "body": base64(&body_of(&signed))},
        {"class": "trigger", "origin": {"scheduled": {"follows": "open", "period": {"first": 1000_i64, "every": 60_i64}, "calls": calls}}, "attributes": [], "body": base64(&body_of(&scheduled))},
        {"class": "trigger", "origin": {"scheduled": {"follows": "open", "fact": third.to_string(), "calls": calls}}, "attributes": [], "body": base64(&body_of(&by_fact))},
        {"class": "trigger", "origin": {"reacting": {"follows": "closed", "calls": calls}}, "attributes": [{"attribute": third.to_string(), "mark": "not_sensitive"}], "body": base64(&body_of(&reacting))},
        {"class": "agent", "access": "open", "state": state.to_string(), "first": "active", "mark": "not_sensitive", "attributes": [{"attribute": other.to_string(), "mark": "sensitive"}], "steps": [{"from": "active", "to": "retired"}], "body": base64(&body_of(&agent))},
        {"class": "entity", "access": "closed", "state": state.to_string(), "first": "open", "mark": "not_sensitive", "attributes": [{"attribute": third.to_string(), "mark": "sensitive"}, {"attribute": other.to_string(), "mark": "not_sensitive"}], "steps": [{"from": "open", "to": "closed"}, {"from": "open", "to": "held"}, {"from": "held", "to": "closed"}], "valued": {"measures": [{"value": measure.to_string()}], "owe": true, "hold": false}, "body": base64(&body_of(&entity))},
        {"class": "entity", "access": "open", "state": state.to_string(), "first": "new", "mark": "sensitive", "attributes": [], "steps": [], "valued": {"undeclared": true}, "body": base64(&body_of(&plain))},
        {"class": "transaction", "effects": [{"value": "membership"}, {"value": "value"}], "attributes": [{"attribute": other.to_string(), "mark": "not_sensitive"}, {"attribute": state.to_string(), "mark": "sensitive"}], "body": base64(&body_of(&transaction))},
    ]);
    write("operations.json", &operations)?;
    write("bodies.json", &written)
}

/// The founding act of a fixed wall, signed by the fixed key under fixed ids, as `jowgik found` makes it (crates/cli/src/lib.rs).
#[test]
fn the_founding_act_is_written_for_the_sdk_to_equal() -> Result<(), Failure> {
    let (wall, origin, key_id, action, claim) = (fixed(0x10), fixed(0x11), fixed(0x12), fixed(0x13), fixed(0x14));
    let founder = Founder::of(wall)?;
    let agent = founder.agent();
    let place = Place::new(wall, KeyIds::new(origin, key_id, agent), action);
    let ids = place.key();
    let key = OriginKey::new(|named| ids.named(named), &SECRET)?;
    let signer = place.signer(key, claim)?;
    let declarations = [state::declared(STATE)?];
    let command = founder.command(signer, "founds the wall", &declarations)?;
    let bytes = command.encode()?;
    let public = OriginKey::public_of(&SECRET)?;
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
    write("founding.json", &written)
}
