//! A start of a kind that declares links, over real HTTP (ADR 0004; founder-rulings.md#place, 2026-12-01, "yes. put an agent on it", and
//! his "yes" to the six points): `kind("Sale").start({ vehicle, buyer })` is one signed act, the start of the Sale and one new node of the
//! Deal kind per link, each holding the Sale first and the linked unit, applied whole or refused whole; the act's operation is the
//! start's; a link to a unit of another kind is refused with its code; a required link missing refuses the start; and a read by names
//! returns each linked unit under its field. The harness is `def_transaction`'s with the part these tests do not use left out.
//! Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

mod harness;

use crate::harness::{Deployer, Reply, Server, KeyedWall};
use support::failure::Failure;
use action::operation::Operation;
use base::id::{self, Uuid};
use serve::deploy::Target;
use contract::wire::{Asked, Environment};
use serde_json::{Value, json};

/// The engine's code of a start that names a unit of another kind than its link declares.
const LINK_TARGET_WRONG_KIND: &str = "JG1353";
/// The engine's code of a start that names a unit the wall does not hold.
const LINK_TARGET_UNKNOWN: &str = "JG1352";
/// The engine's code of a start that names a link its kind does not declare.
const LINK_FIELD_UNKNOWN: &str = "JG1703";
/// The engine's code of a start that names a link twice.
const LINK_FIELD_REPEATED: &str = "JG1704";
/// The engine's code of a start that names no unit for a required link.
const LINK_REQUIRED_MISSING: &str = "JG1705";

fn text_limits(choices: &[&str]) -> Value {
    json!({"type": "text", "shortest": 1, "longest": 40, "format": ["letter", "space"], "choices": {"only": choices}})
}

/// An entity kind named `name` with one state of two values and, when `links` is given, the links it declares.
fn entity(name: &str, links: Option<Value>) -> Value {
    let mut kind = json!({
        "name": name, "atom": "entity", "access": "open", "state": "status", "first": "open",
        "steps": [{"from": "open", "to": "frozen"}],
        "facts": [{"name": "status", "sensitive": false, "required": true, "limits": text_limits(&["open", "frozen"])}],
    });
    if let (Value::Object(parts), Some(links)) = (&mut kind, links) {
        let _earlier = parts.insert(String::from("links"), links);
    }
    kind
}

/// The node kind of a deal: one node state, `open`, and a Sale, a Vehicle and a Buyer among its member kinds.
fn deal() -> Value {
    json!({
        "name": "Deal", "atom": "membership", "access": "open", "state": "status", "first": "open",
        "steps": [{"from": "open", "to": "frozen"}],
        "facts": [{"name": "status", "sensitive": false, "required": true, "limits": text_limits(&["open", "frozen"])}],
        "membership": {
            "node_states": ["open", "frozen"], "member_states": ["open", "frozen"], "member_kinds": ["Sale", "Vehicle", "Buyer", "Other"],
            "counts": [
                {"node_state": "open", "member_state": "open", "per_node": {"type": "any"}, "per_member": {"type": "any"}},
                {"node_state": "open", "member_state": "frozen", "per_node": {"type": "any"}, "per_member": {"type": "any"}},
                {"node_state": "frozen", "member_state": "open", "per_node": {"type": "any"}, "per_member": {"type": "any"}},
                {"node_state": "frozen", "member_state": "frozen", "per_node": {"type": "any"}, "per_member": {"type": "any"}}
            ],
            "pairs": "any", "duplicates": "allowed", "direction": "flat"
        }
    })
}

/// The file: a Sale that links to a Vehicle (required) and a Buyer (optional) through a Deal, those two kinds, an Other that is neither,
/// and the Deal.
fn shop() -> String {
    let links = json!([
        {"field": "vehicle", "kind": "Vehicle", "through": "Deal", "state": "open", "required": true},
        {"field": "buyer", "kind": "Buyer", "through": "Deal", "state": "open", "required": false}
    ]);
    json!({"kinds": [entity("Sale", Some(links)), entity("Vehicle", None), entity("Buyer", None), entity("Other", None), deal()]}).to_string()
}

/// A project wall (live) and a developer's sandbox wall under it, the shop's kinds deployed to the sandbox.
struct Shop {
    server: Server,
    project: KeyedWall,
    sandbox: KeyedWall,
}

impl Shop {
    fn made() -> Result<Self, Failure> {
        let server = Server::start()?;
        let project = KeyedWall::found(&server, &Environment::Live)?;
        let sandbox = KeyedWall::found_under(&server, &Environment::Sandbox, &project)?;
        let shop = Self { server, project, sandbox };
        let answers = Deployer { server: &shop.server, project: &shop.project, wall: &shop.sandbox, target: Target::Sandbox }.run(&self::shop())?;
        if answers.last().is_some_and(serve::deploy::DeployAnswer::done) { Ok(shop) } else { Err(Failure::missing("end of the deploy", &answers)) }
    }

    /// The reply to a start of `kind` in the state `open`, naming `links` as `{field, unit}`, by the front's translation of a body written
    /// with names, signed for `operation`.
    fn start_as(&self, kind: &str, links: &[(&str, Uuid)], operation: &Operation) -> Result<Reply, Failure> {
        let fact = json!({"name": "status", "value": {"type": "text", "value": "open"}, "stance": "assert"});
        let linked: Vec<Value> = links.iter().map(|(field, unit)| json!({"field": field, "unit": unit.to_string()})).collect();
        let body = json!({
            "reason": format!("starts a {kind}"),
            "declarations": [], "kinds_declared": [], "nodes_begun": [], "transfers": [],
            "starts": [{"kind": kind, "facts": [fact], "links": linked}],
            "changes": [], "reads": [], "joins": [], "leaves": [], "keys_begun": [], "keys_ended": [],
            "trigger_facts": [], "trigger_under": "generic", "action_facts": [], "transaction_facts": [], "transaction_under": "generic",
            "call": "nothing",
        });
        let text = body.to_string();
        let proof = self.sandbox.proof_json(Asked::Written.named(self.sandbox.wall, &text)?)?;
        let asked = json!({"project": self.project.wall.to_string(), "body": text, "proof": proof});
        let turned = self.server.send("POST", &format!("/v1/walls/{}/acts/named", self.sandbox.wall), None, Some(&asked))?;
        self.sandbox.act_text(&self.server, &turned.text("body", "the translation")?, operation)
    }

    /// A unit of `kind` started with no link.
    fn plain(&self, kind: &str) -> Result<Uuid, Failure> {
        let started = self.start_as(kind, &[], &Operation::Start)?;
        let _transaction = started.applied(&format!("a {kind} started"))?;
        started.units()?.first().copied().ok_or_else(|| Failure::missing("one unit", &started))
    }

    /// The links a read by names of `unit` shows: each field with its unit and node.
    fn links_of(&self, unit: Uuid) -> Result<Vec<(String, String, String)>, Failure> {
        let proof = self.sandbox.proof_json(Asked::Looked.listing(unit, &[])?)?;
        let body = json!({"project": self.project.wall.to_string(), "names": [], "proof": proof});
        let read = self.server.send("POST", &format!("/v1/walls/{}/units/{unit}/named", self.sandbox.wall), None, Some(&body))?;
        let listed = read.body.get("links").and_then(Value::as_array).ok_or_else(|| Failure::missing("links", &read))?;
        let part = |each: &Value, name: &str| each.get(name).and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("text", each).within(name));
        listed.iter().map(|each| Ok((part(each, "field")?, part(each, "unit")?, part(each, "node")?))).collect()
    }
}

/// A start that names its two links is one act, signed and accepted as the operation start: the Sale is started and `get` returns the
/// Vehicle under `vehicle` and the Buyer under `buyer`, each by a node of its own.
#[test]
fn atomic_a_start_that_names_its_links_is_one_act_of_the_start_and_get_returns_the_linked_units_by_field() -> Result<(), Failure> {
    let shop = Shop::made()?;
    let (vehicle, buyer) = (shop.plain("Vehicle")?, shop.plain("Buyer")?);
    let started = shop.start_as("Sale", &[("vehicle", vehicle), ("buyer", buyer)], &Operation::Start)?;
    let _transaction = started.applied("a sale that names its vehicle and its buyer")?;
    let sale = started.units()?.first().copied().ok_or_else(|| Failure::missing("sale", &started))?;
    // The wall reopened from what it stored, as the sealer reads it, and the act it holds is still the one read back.
    let _signed = shop.server.seal(shop.sandbox.wall, &Environment::Sandbox)?;
    let mut got = shop.links_of(sale)?;
    got.sort();
    let fields: Vec<(&str, String)> = got.iter().map(|(field, unit, _node)| (field.as_str(), unit.clone())).collect();
    let want = vec![("buyer", buyer.to_string()), ("vehicle", vehicle.to_string())];
    let nodes: std::collections::BTreeSet<&String> = got.iter().map(|(_field, _unit, node)| node).collect();
    if fields == want && nodes.len() == 2 { Ok(()) } else { Err(Failure::unequal("the links by field, each by its own node", &want, &got)) }
}

/// The act is the start's alone: the same body signed as a join is refused, so the act's operation is not a join.
#[test]
fn correct_the_operation_of_a_start_with_links_is_the_start_and_no_join() -> Result<(), Failure> {
    let shop = Shop::made()?;
    let vehicle = shop.plain("Vehicle")?;
    let as_join = shop.start_as("Sale", &[("vehicle", vehicle)], &Operation::Join)?;
    if as_join.body.get("outcome").and_then(Value::as_str) == Some("applied") {
        return Err(Failure::missing("refusal of a start with links signed as a join", &as_join));
    }
    Ok(())
}

/// A link to a unit of another kind is refused with its code, whole: the sale is not started, so a start that follows names the
/// Vehicle and the read of its Sale shows only that one.
#[test]
fn atomic_a_link_to_a_unit_of_another_kind_is_refused_and_writes_nothing() -> Result<(), Failure> {
    let shop = Shop::made()?;
    let (vehicle, other) = (shop.plain("Vehicle")?, shop.plain("Other")?);
    shop.start_as("Sale", &[("vehicle", other)], &Operation::Start)?.refused(409, LINK_TARGET_WRONG_KIND, "a vehicle that is another kind")?;
    shop.start_as("Sale", &[("vehicle", id::issue())], &Operation::Start)?.refused(409, LINK_TARGET_UNKNOWN, "a vehicle no wall holds")?;
    let started = shop.start_as("Sale", &[("vehicle", vehicle)], &Operation::Start)?;
    let _transaction = started.applied("a sale after the refused ones")?;
    let sale = started.units()?.first().copied().ok_or_else(|| Failure::missing("sale", &started))?;
    let got: Vec<String> = shop.links_of(sale)?.into_iter().map(|(field, _unit, _node)| field).collect();
    if got == ["vehicle"] { Ok(()) } else { Err(Failure::unequal("the links of the sale", &["vehicle"], &got)) }
}

/// A required link left out refuses the start with its code; an optional one left out does not; a field the kind does not declare, and a
/// field named twice, are refused with theirs; a kind that declares no link refuses any.
#[test]
fn correct_a_required_link_missing_a_field_unknown_or_twice_is_refused_with_its_code() -> Result<(), Failure> {
    let shop = Shop::made()?;
    let (vehicle, buyer) = (shop.plain("Vehicle")?, shop.plain("Buyer")?);
    shop.start_as("Sale", &[("buyer", buyer)], &Operation::Start)?.refused(400, LINK_REQUIRED_MISSING, "no vehicle")?;
    shop.start_as("Sale", &[("vehicle", vehicle), ("seller", buyer)], &Operation::Start)?.refused(400, LINK_FIELD_UNKNOWN, "a field the kind does not declare")?;
    shop.start_as("Sale", &[("vehicle", vehicle), ("vehicle", vehicle)], &Operation::Start)?.refused(400, LINK_FIELD_REPEATED, "a field twice")?;
    shop.start_as("Vehicle", &[("vehicle", vehicle)], &Operation::Start)?.refused(400, LINK_FIELD_UNKNOWN, "a link on a kind that declares none")?;
    let _without_buyer = shop.start_as("Sale", &[("vehicle", vehicle)], &Operation::Start)?.applied("an optional link left out")?;
    Ok(())
}
