//! An operation kind whose steps include a transfer, called as one signed command over real HTTP (ADR 0004; design.md 4.1 and section 5;
//! founder, 2026-12-01: "yes. transfer is an act, no?"). The kinds are deployed from a definitions file whose operation kind writes the
//! `transfer` step; the call is a signed command that carries the request key an act that moves value needs (JG414), so "a sale started,
//! the payment received" is one act: applied whole, or refused whole with the engine's code and nothing written. The harness is
//! `def_transaction`'s (an existing test file, left as it is), included by path. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), Failure>`.

#[path = "../def_transaction/harness.rs"]
mod harness;

use crate::harness::{Deployer, Reply, Server, KeyedWall};
use action::operation::Operation;
use base::fact::FactValue;
use base::id::Uuid;
use engine::command::Command;
use serve::deploy::Target;
use contract::names::Names;
use contract::wire::{Asked, Environment};
use serde_json::{Value, json};
use support::failure::Failure;

/// The engine's code of an argument the call does not give.
const ARGUMENT_MISSING: &str = "JG1226";
/// The engine's code of a measure the unit's kind does not declare.
const MEASURE_NOT_IN_KIND: &str = "JG1212";
/// The engine's code of a unit handed in for a parameter typed by another kind.
const UNIT_WRONG_KIND: &str = "JG1280";

/// A text of up to forty letters, of the values `choices` names, as the file writes a fact's limits.
fn text_limits(choices: &[&str]) -> Value {
    json!({"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": {"only": choices}})
}

/// A kind as the file writes it: an entity or an operation, one state of two values, one required fact.
fn kind(name: &str, atom: &str, more: Option<(&str, Value)>) -> Value {
    let mut kind = json!({
        "name": name,
        "atom": atom,
        "access": "open",
        "state": "status",
        "first": "open",
        "steps": [{"from": "open", "to": "frozen"}, {"from": "frozen", "to": "open"}],
        "facts": [
            {"name": "status", "sensitive": false, "required": true, "limits": text_limits(&["open", "frozen"])},
            {"name": "title", "sensitive": false, "required": false, "limits": {"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": "any"}}
        ],
    });
    if let (Value::Object(parts), Some((part, value))) = (&mut kind, more) {
        let _earlier = parts.insert(String::from(part), value);
    }
    kind
}

/// An operation kind that starts a sale and moves the price of it in `currency` from the payer to the till: its grant is the start it calls.
fn paying(name: &str, currency: &str) -> Value {
    let body = json!({
        "name": name,
        "grant": "start",
        "parameters": [
            {"name": "payer", "type": {"unit": "Source"}},
            {"name": "till", "type": {"unit": "Till"}},
            {"name": "price", "type": "amount"},
            {"name": "label", "type": "text"}
        ],
        "steps": [
            {"start": {"unit": "sale", "kind": "Sale", "facts": [{"fact": "title", "parameter": "label"}]}},
            {"transfer": {"from": "payer", "to": "till", "currency": currency, "amount": "price"}}
        ],
        "attributes": [{"name": "title", "sensitive": false}]
    });
    kind(name, "operation", Some(("operation", body)))
}

/// The file: a source that may owe won and dollars, a till that holds won only, a sale, and two operation kinds, one paying in won and one in dollars.
fn shop() -> String {
    let source = kind("Source", "entity", Some(("value", json!({"owe": true, "hold": false, "measures": ["KRW", "USD"]}))));
    let till = kind("Till", "entity", Some(("value", json!({"owe": false, "hold": true, "measures": ["KRW"]}))));
    json!({"kinds": [source, till, kind("Sale", "entity", None), paying("PaySale", "KRW"), paying("PayDollars", "USD")]}).to_string()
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

    /// A unit of the kind `kind` started in the state `open`, by the front's translation of a body written with names.
    fn start(&self, kind: &str) -> Result<Uuid, Failure> {
        let fact = json!({"name": "status", "value": {"type": "text", "value": "open"}, "stance": "assert"});
        let body = json!({
            "reason": format!("starts a {kind}"),
            "declarations": [], "kinds_declared": [], "nodes_begun": [], "transfers": [],
            "starts": [{"kind": kind, "facts": [fact]}],
            "changes": [], "reads": [], "joins": [], "leaves": [], "keys_begun": [], "keys_ended": [],
            "trigger_facts": [], "trigger_under": "generic", "action_facts": [], "transaction_facts": [], "transaction_under": "generic",
            "call": "nothing",
        });
        let text = body.to_string();
        let proof = self.sandbox.proof_json(Asked::Written.named(self.sandbox.wall, &text)?)?;
        let asked = json!({"project": self.project.wall.to_string(), "body": text, "proof": proof});
        let turned = self.server.send("POST", &format!("/v1/walls/{}/acts/named", self.sandbox.wall), None, Some(&asked))?;
        let started = self.sandbox.act_text(&self.server, &turned.text("body", "the translation")?, &Operation::Start)?;
        let _transaction = started.applied(&format!("a {kind} started"))?;
        started.units()?.first().copied().ok_or_else(|| Failure::missing("unit", &started))
    }

    /// The call of the operation kind `name` (version 1) as a signed command, handing in `payer` and `till`, with `price` when it is given.
    fn calling(&self, name: &str, price: Option<i64>, payer: Uuid, till: Uuid) -> Result<Reply, Failure> {
        let label = FactValue::text("open")?;
        let mut arguments = vec![("label", label)];
        if let Some(minor) = price {
            arguments.push(("price", FactValue::amount(minor)?));
        }
        let command = Command::new(self.sandbox.signer()?, format!("calls {name}"), Vec::new())
            ?
            .calling_handing(name, 1, Operation::Start, &arguments, &[("payer", payer), ("till", till)])?;
        self.sandbox.act_command(&self.server, &command)
    }

    /// What `unit` holds in `currency`, or none when it never held value in it.
    fn holding(&self, unit: Uuid, currency: &str) -> Result<Option<i64>, Failure> {
        let proof = self.sandbox.proof_json(Asked::Looked.listing(unit, &[])?)?;
        let body = json!({"project": self.project.wall.to_string(), "names": [], "proof": proof});
        let read = self.server.send("POST", &format!("/v1/walls/{}/units/{unit}/named", self.sandbox.wall), None, Some(&body))?;
        let measure = Names::of(self.project.wall).measure(currency)?.to_string();
        let holdings = read.body.get("holdings").and_then(Value::as_array).ok_or_else(|| Failure::missing("holdings", &read))?;
        Ok(holdings.iter().find(|each| each.get("measure").and_then(Value::as_str) == Some(measure.as_str())).and_then(|each| each.get("balance").and_then(Value::as_i64)))
    }
}

/// A call of an operation kind that starts a sale and transfers the price is one act: applied whole, the sale started and the payment moved
/// together, the till holding what the payer owes.
#[test]
fn atomic_a_call_that_starts_a_sale_and_transfers_its_price_is_applied_whole() -> Result<(), Failure> {
    let shop = Shop::made()?;
    let (payer, till) = (shop.start("Source")?, shop.start("Till")?);
    let called = shop.calling("PaySale", Some(25_000), payer, till)?;
    let _transaction = called.applied("the sale paid")?;
    let started = called.units()?;
    if !started.iter().any(|each| *each != payer && *each != till) {
        return Err(Failure::missing("sale started by the same act", &started));
    }
    if shop.holding(till, "KRW")? != Some(25_000) || shop.holding(payer, "KRW")? != Some(-25_000) {
        return Err(Failure::unequal("the won the till holds and the payer owes", &25_000, "other amounts"));
    }
    Ok(())
}

/// A call whose currency the till's kind does not declare is refused with the engine's code, whole: no holding moves in dollars, and the
/// won of an earlier act stay where they were.
#[test]
fn atomic_a_call_in_a_currency_the_till_does_not_declare_is_refused_whole_and_writes_nothing() -> Result<(), Failure> {
    let shop = Shop::made()?;
    let (payer, till) = (shop.start("Source")?, shop.start("Till")?);
    let _paid = shop.calling("PaySale", Some(100), payer, till)?.applied("the first sale paid")?;
    shop.calling("PayDollars", Some(7), payer, till)?.refused(409, MEASURE_NOT_IN_KIND, "dollars to a till that holds won only")?;
    if shop.holding(till, "USD")?.is_some() || shop.holding(payer, "USD")?.is_some() {
        return Err(Failure::unequal("a holding in dollars after the refused call", "none", "one"));
    }
    if shop.holding(till, "KRW")? != Some(100) || shop.holding(payer, "KRW")? != Some(-100) {
        return Err(Failure::unequal("the won of the first act", "as they were", "changed"));
    }
    Ok(())
}

/// A unit handed in for a parameter typed by another kind is refused with the engine's code, whole: the sale the same call would have
/// started is not started and no holding moves.
#[test]
fn atomic_a_payer_of_the_wrong_kind_refuses_the_whole_call() -> Result<(), Failure> {
    let shop = Shop::made()?;
    let (till, other) = (shop.start("Till")?, shop.start("Till")?);
    shop.calling("PaySale", Some(5), other, till)?.refused(409, UNIT_WRONG_KIND, "a till handed in where a source is asked")?;
    if shop.holding(till, "KRW")?.is_some() || shop.holding(other, "KRW")?.is_some() {
        return Err(Failure::unequal("a holding after the refused call", "none", "one"));
    }
    Ok(())
}

/// A call with no amount is refused with the engine's code for a missing argument, and nothing is written.
#[test]
fn correct_a_call_with_no_amount_is_refused() -> Result<(), Failure> {
    let shop = Shop::made()?;
    let (payer, till) = (shop.start("Source")?, shop.start("Till")?);
    shop.calling("PaySale", None, payer, till)?.refused(409, ARGUMENT_MISSING, "a call that gives no price")?;
    if shop.holding(till, "KRW")?.is_some() || shop.holding(payer, "KRW")?.is_some() {
        return Err(Failure::unequal("a holding after the refused call", "none", "one"));
    }
    Ok(())
}
