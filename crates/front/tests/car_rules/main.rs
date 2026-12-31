//! The founder's car story on 2026-12-01, over real HTTP against Postgres (ADR 0004; founder-rulings.md#atoms-and-units, 2026-12-01,
//! "do it"): a car is registered in the yard with its VIN missing, sold to a buyer outside Korea, and needs deregistration papers;
//! the buyer then reviews the seller. The rules are the developer's, written in the definitions file over the generic operators
//! (founder, 2026-11-17: "we define set of generic operations allowed. the kinds and values will be only compared."): a car moves
//! to `deregistered` only when it holds its VIN, and a review below three stars carries a comment. The engine judges both at each act
//! and refuses with the operator's own code; nothing of a refused act is written. The harness is `link_expand`'s, read from its file.
//! Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

#[path = "../link_expand/harness.rs"]
mod harness;

use crate::harness::{Deployer, Reply, Server, KeyedWall};
use support::failure::Failure;
use action::operation::Operation;
use base::id::Uuid;
use contract::definitions::{Definitions, Fault};
use serve::deploy::Target;
use contract::names::Names;
use contract::wire::{Asked, Environment};
use serde_json::{Value, json};

/// The operators crate's code of an `implies` that does not hold.
const MUST_IMPLY: &str = "JG1332";
/// The definitions file's code of a rule naming a fact its kind does not list.
const RULE_FACT_UNKNOWN: &str = "JG1591";

/// A text fact's limits: up to `longest` characters of `format`, any value or only `choices`.
fn text(longest: i64, format: &[&str], choices: Option<&[&str]>) -> Value {
    let choices = match choices {
        Some(only) => json!({"only": only}),
        None => json!("any"),
    };
    json!({"type": "text", "shortest": 1, "longest": longest, "format": format, "choices": choices})
}

fn fact(name: &str, required: bool, limits: &Value) -> Value {
    json!({"name": name, "sensitive": false, "required": required, "limits": limits})
}

/// The name of the state fact of the kind `name`: each kind its own, since one fact name has one definition in a file.
fn state_of(name: &str) -> String {
    format!("{}_state", name.to_lowercase())
}

/// An entity kind named `name` in its own state fact, starting at the first of `states` with `steps`, its other facts, links and
/// rules.
fn entity(name: &str, states: &[&str], steps: &[(&str, &str)], facts: &[Value], links: Option<Value>, rules: Option<Value>) -> Value {
    let state = state_of(name);
    let mut all = vec![fact(&state, true, &text(16, &["letter"], Some(states)))];
    all.extend(facts.iter().cloned());
    let steps: Vec<Value> = steps.iter().map(|(from, to)| json!({"from": from, "to": to})).collect();
    let mut kind = json!({"name": name, "atom": "entity", "access": "open", "state": state, "first": states.first(), "steps": steps, "facts": all});
    if let Value::Object(parts) = &mut kind {
        if let Some(links) = links {
            let _earlier = parts.insert(String::from("links"), links);
        }
        if let Some(rules) = rules {
            let _earlier = parts.insert(String::from("rules"), rules);
        }
    }
    kind
}

/// Every state a member of a Deal may be in: the states of the Sale, the Vehicle, the Buyer, the Seller and the Review.
const MEMBER_STATES: [&str; 9] = ["agreed", "closed", "registered", "sold", "deregistered", "active", "posted", "hidden", "open"];

/// The node kind that joins a sale to its car and its buyer, and a review to its seller: a member may be in any state its own kind
/// names, each pair of node state and member state with any count.
fn deal() -> Value {
    let any = json!({"type": "any"});
    let counts: Vec<Value> = ["open", "closed"]
        .iter()
        .flat_map(|node| MEMBER_STATES.iter().map(move |member| (node, member)))
        .map(|(node, member)| json!({"node_state": node, "member_state": member, "per_node": any, "per_member": any}))
        .collect();
    json!({
        "name": "Deal", "atom": "membership", "access": "open", "state": "deal_state", "first": "open",
        "steps": [{"from": "open", "to": "closed"}],
        "facts": [fact("deal_state", true, &text(16, &["letter"], Some(&["open", "closed"])))],
        "membership": {
            "node_states": ["open", "closed"], "member_states": MEMBER_STATES, "member_kinds": ["Sale", "Vehicle", "Buyer", "Review", "Seller"],
            "counts": counts,
            "pairs": "any", "duplicates": "allowed", "direction": "flat"
        }
    })
}

/// The car's rule: a move to `deregistered` holds only when the car holds its VIN.
fn papers_need_vin() -> Value {
    json!([{
        "left": {"check": {"left": {"fact": "vehicle_state"}, "operator": "equal", "right": {"value": {"type": "text", "value": "deregistered"}}}},
        "operator": "implies",
        "right": {"present": "vin"}
    }])
}

/// The review's rule: a rating below three holds only with a comment.
fn low_rating_needs_comment() -> Value {
    json!([{
        "left": {"check": {"left": {"fact": "rating"}, "operator": "less_than", "right": {"value": {"type": "number", "value": 3}}}},
        "operator": "implies",
        "right": {"present": "comment"}
    }])
}

/// The yard's file: Vehicle (its rules `vehicle_rules`), Buyer, Seller, Sale (linked to its vehicle and buyer), Review (linked to its
/// seller) and the Deal node.
fn yard(vehicle_rules: &Value) -> String {
    let vehicle = entity(
        "Vehicle",
        &["registered", "sold", "deregistered"],
        &[("registered", "sold"), ("sold", "deregistered")],
        &[fact("vin", false, &text(17, &["letter", "digit"], None))],
        None,
        Some(vehicle_rules.clone()),
    );
    let buyer = entity("Buyer", &["active", "closed"], &[("active", "closed")], &[fact("country", true, &text(16, &["letter"], Some(&["korea", "japan", "russia", "kenya"])))], None, None);
    let seller = entity("Seller", &["active", "closed"], &[("active", "closed")], &[], None, None);
    let sale_links = json!([
        {"field": "vehicle", "kind": "Vehicle", "through": "Deal", "state": "open", "required": true},
        {"field": "buyer", "kind": "Buyer", "through": "Deal", "state": "open", "required": true}
    ]);
    let sale = entity("Sale", &["agreed", "closed"], &[("agreed", "closed")], &[], Some(sale_links), None);
    let review_links = json!([{"field": "seller", "kind": "Seller", "through": "Deal", "state": "open", "required": true}]);
    let review = entity(
        "Review",
        &["posted", "hidden"],
        &[("posted", "hidden")],
        &[fact("rating", true, &json!({"type": "number", "least": 1_i64, "most": 5_i64})), fact("comment", false, &text(200, &["letter", "digit", "space"], None))],
        Some(review_links),
        Some(low_rating_needs_comment()),
    );
    json!({"kinds": [vehicle, buyer, seller, sale, review, deal()]}).to_string()
}

fn text_fact(name: &str, value: &str) -> Value {
    json!({"name": name, "value": {"type": "text", "value": value}, "stance": "assert"})
}

fn number_fact(name: &str, value: i64) -> Value {
    json!({"name": name, "value": {"type": "number", "value": value}, "stance": "assert"})
}

/// A project wall (live) and a developer's sandbox wall under it, the yard's kinds deployed to the sandbox.
struct Yard {
    server: Server,
    project: KeyedWall,
    sandbox: KeyedWall,
}

impl Yard {
    fn made() -> Result<Self, Failure> {
        let server = Server::start()?;
        let project = KeyedWall::found(&server, &Environment::Live)?;
        let sandbox = KeyedWall::found_under(&server, &Environment::Sandbox, &project)?;
        let yard = Self { server, project, sandbox };
        let answers = Deployer { server: &yard.server, project: &yard.project, wall: &yard.sandbox, target: Target::Sandbox }.run(&self::yard(&papers_need_vin()))?;
        if answers.last().is_some_and(serve::deploy::DeployAnswer::done) { Ok(yard) } else { Err(Failure::missing("end of the deploy", &answers)) }
    }

    /// The reply to `starts` and `changes`, written with names, translated by the front and signed for `operation`.
    fn act(&self, starts: &Value, changes: &Value, operation: &Operation) -> Result<Reply, Failure> {
        let body = json!({
            "reason": "the yard's story",
            "declarations": [], "kinds_declared": [], "nodes_begun": [], "transfers": [],
            "starts": starts, "changes": changes, "reads": [], "joins": [], "leaves": [], "keys_begun": [], "keys_ended": [],
            "trigger_facts": [], "trigger_under": "generic", "action_facts": [], "transaction_facts": [], "transaction_under": "generic",
            "call": "nothing",
        });
        let text = body.to_string();
        let proof = self.sandbox.proof_json(Asked::Written.named(self.sandbox.wall, &text)?)?;
        let asked = json!({"project": self.project.wall.to_string(), "body": text, "proof": proof});
        let turned = self.server.send("POST", &format!("/v1/walls/{}/acts/named", self.sandbox.wall), None, Some(&asked))?;
        self.sandbox.act_text(&self.server, &turned.text("body", "the translation")?, operation)
    }

    /// The reply to a start of `kind` stating `facts` and naming `links` as `{field, unit}`.
    fn start(&self, kind: &str, facts: &[Value], links: &[(&str, Uuid)]) -> Result<Reply, Failure> {
        let linked: Vec<Value> = links.iter().map(|(field, unit)| json!({"field": field, "unit": unit.to_string()})).collect();
        self.act(&json!([{"kind": kind, "facts": facts, "links": linked}]), &json!([]), &Operation::Start)
    }

    /// The one unit a start of `kind` made, which must be applied.
    fn started(&self, kind: &str, facts: &[Value], links: &[(&str, Uuid)], what: &str) -> Result<Uuid, Failure> {
        let reply = self.start(kind, facts, links)?;
        let _transaction = reply.applied(what)?;
        reply.units()?.first().copied().ok_or_else(|| Failure::missing("one unit", &reply).within(what))
    }

    /// The reply to a change of `unit` stating `facts`, signed for `operation`.
    fn change(&self, unit: Uuid, facts: &[Value], operation: &Operation) -> Result<Reply, Failure> {
        self.act(&json!([]), &json!([{"target": {"unit": unit.to_string()}, "facts": facts}]), operation)
    }
}

/// The story whole: the car registered without its VIN, sold to a buyer in Japan, refused deregistration while the VIN is missing
/// (JG1332, the operator's own code), then deregistered once the VIN is stated; the buyer's two-star review of the seller refused
/// without a comment and applied with one.
#[test]
fn enforced_a_car_sold_abroad_is_deregistered_only_with_its_vin_and_a_low_review_carries_a_comment() -> Result<(), Failure> {
    let yard = Yard::made()?;
    let car = yard.started("Vehicle", &[text_fact("vehicle_state", "registered")], &[], "a car registered with no VIN")?;
    let buyer = yard.started("Buyer", &[text_fact("buyer_state", "active"), text_fact("country", "japan")], &[], "a buyer in Japan")?;
    let seller = yard.started("Seller", &[text_fact("seller_state", "active")], &[], "the seller")?;
    let _sale = yard.started("Sale", &[text_fact("sale_state", "agreed")], &[("vehicle", car), ("buyer", buyer)], "the sale of the car to the buyer")?;
    let _sold = yard.change(car, &[text_fact("vehicle_state", "sold")], &Operation::State)?.applied("the car sold, its VIN still missing")?;
    yard.change(car, &[text_fact("vehicle_state", "deregistered")], &Operation::State)?.refused(409, MUST_IMPLY, "papers for a car with no VIN")?;
    let _vin = yard.change(car, &[text_fact("vin", "KMHD84LF5JU123456")], &Operation::State)?.applied("the VIN stated")?;
    let _papers = yard.change(car, &[text_fact("vehicle_state", "deregistered")], &Operation::State)?.applied("papers once the VIN is held")?;
    let review = |facts: &[Value]| -> Result<Reply, Failure> {
        let mut all = vec![text_fact("review_state", "posted")];
        all.extend(facts.iter().cloned());
        yard.start("Review", &all, &[("seller", seller)])
    };
    review(&[number_fact("rating", 2)])?.refused(409, MUST_IMPLY, "a two-star review with no comment")?;
    let _posted = review(&[number_fact("rating", 2), text_fact("comment", "papers came late")])?.applied("a two-star review with its comment")?;
    let _five = review(&[number_fact("rating", 5)])?.applied("a five-star review with no comment")?;
    Ok(())
}

/// A rule that names a fact its kind does not list is refused at the file, with its code, before any kind is built.
#[test]
fn enforced_a_rule_over_a_fact_the_kind_does_not_list_is_refused_with_its_code() -> Result<(), Failure> {
    let wrong = json!([{"left": {"present": "plate"}, "operator": "equal", "right": {"value": {"type": "yes_no", "value": true}}}]);
    let written = yard(&wrong);
    let parsed = Definitions::parse(&written)?;
    let refused = parsed.compile(&Names::of(base::id::issue()), &written).err().ok_or_else(|| Failure::missing("refusal of a rule over an unlisted fact", &written))?;
    if refused.fault() == Fault::RuleFactUnknown && refused.code() == RULE_FACT_UNKNOWN { Ok(()) } else { Err(Failure::unequal("the fault and its code", &(Fault::RuleFactUnknown, RULE_FACT_UNKNOWN), &refused)) }
}
