//! Money over real HTTP: a bank's kinds deployed from a definitions file, which declares the measures in the wall; accounts started by the
//! kinds' names; transfers written by the currency's name and applied by the engine; and the holdings a unit's read shows. Every refusal
//! is the engine's own code, asserted exactly: a path balances by construction (design.md section 5), so the engine refuses a move for the
//! measure, the kind or the sides, never for a balance.

use crate::definitions::bank as bank_file;
use crate::harness::{Deployer, Reply, Server, Wall, shown};
use action::operation::Operation;
use base::id::Uuid;
use engine::command::Command;
use serve::deploy::Target;
use contract::names::Names;
use contract::wire::{Asked, Environment};
use record::path::Move;
use serde_json::{Value, json};

/// The engine's code of a holding that would go below zero where the unit may not owe.
const BELOW_ZERO: &str = "JG312";
/// The engine's code of a holding that would go above zero where the unit may not hold.
const ABOVE_ZERO: &str = "JG313";
/// The engine's code of a measure the unit's kind does not declare.
const MEASURE_NOT_IN_KIND: &str = "JG1212";
/// The engine's code of a measure the wall does not declare.
const MEASURE_NOT_DECLARED: &str = "JG068";
/// The engine's code of an ask that moves value and carries no custom key.
const VALUE_WITHOUT_KEY: &str = "JG414";

/// A project wall (live) and a developer's sandbox wall under it, the bank's kinds deployed to the sandbox.
struct Bank {
    server: Server,
    project: Wall,
    sandbox: Wall,
}

impl Bank {
    fn made() -> Result<Self, String> {
        let server = Server::start()?;
        let project = Wall::found(&server, Environment::Live)?;
        let sandbox = Wall::found_under(&server, Environment::Sandbox, &project)?;
        let bank = Self { server, project, sandbox };
        let answers = bank.deployer().run(&bank_file())?;
        if answers.last().is_some_and(serve::deploy::DeployAnswer::done) { Ok(bank) } else { Err(format!("the deploy did not finish: {answers:?}")) }
    }

    fn deployer(&self) -> Deployer<'_> {
        Deployer { server: &self.server, project: &self.project, wall: &self.sandbox, target: Target::Sandbox }
    }

    /// The body of an act that asks for nothing, with `part` set to `value`.
    fn body(reason: &str, part: &str, value: Value) -> Value {
        let mut body = json!({
            "reason": reason,
            "declarations": [],
            "kinds_declared": [],
            "nodes_begun": [],
            "transfers": [],
            "starts": [],
            "changes": [],
            "reads": [],
            "joins": [],
            "leaves": [],
            "keys_begun": [],
            "keys_ended": [],
            "trigger_facts": [],
            "trigger_under": "generic",
            "action_facts": [],
            "transaction_facts": [],
            "transaction_under": "generic",
            "call": "nothing",
        });
        if let Value::Object(parts) = &mut body {
            let _earlier = parts.insert(String::from(part), value);
        }
        body
    }

    /// `body` written with names, turned into the engine's body by the front, signed for `operation` and posted: the act's reply, or the
    /// translation's own reply when the front refused to translate.
    fn written(&self, body: &Value, operation: Operation) -> Result<Reply, String> {
        let text = body.to_string();
        let proof = self.sandbox.proof_json(Asked::Written.named(self.sandbox.wall, &text).map_err(shown)?)?;
        let asked = json!({"project": self.project.wall.to_string(), "body": text, "proof": proof});
        let turned = self.server.send("POST", &format!("/v1/walls/{}/acts/named", self.sandbox.wall), None, Some(&asked))?;
        if turned.status != 200 {
            return Ok(turned);
        }
        self.sandbox.act_text(&self.server, &turned.text("body", "the translation")?, operation)
    }

    /// A unit of the kind `kind` started in the state `open`.
    fn start(&self, kind: &str) -> Result<Uuid, String> {
        let fact = json!({"name": "status", "value": {"type": "text", "value": "open"}, "stance": "assert"});
        let body = Self::body(&format!("starts a {kind}"), "starts", json!([{"kind": kind, "facts": [fact]}]));
        let started = self.written(&body, Operation::Start)?;
        let _transaction = started.applied(&format!("a {kind} started"))?;
        started.units()?.first().copied().ok_or_else(|| format!("want one unit, got {started:?}"))
    }

    /// An act of the moves `(currency, amount, from, to)` as a signed command, each currency turned to its measure by the project's naming.
    fn moving(&self, moves: &[(&str, i64, Uuid, Uuid)]) -> Result<Reply, String> {
        let names = Names::of(self.project.wall);
        let mut each = Vec::with_capacity(moves.len());
        for (currency, amount, from, to) in moves {
            each.push(Move::declared(names.measure(currency).map_err(shown)?, *amount, *from, *to).map_err(shown)?);
        }
        let command = Command::new(self.sandbox.signer()?, String::from("moves value"), each).map_err(shown)?;
        self.sandbox.act_command(&self.server, &command)
    }

    /// The unit read by the wall's key: its holdings are in the answer.
    fn read(&self, unit: Uuid) -> Result<Reply, String> {
        let proof = self.sandbox.proof_json(Asked::Looked.listing(unit, &[]).map_err(shown)?)?;
        let body = json!({"project": self.project.wall.to_string(), "names": [], "proof": proof});
        self.server.send("POST", &format!("/v1/walls/{}/units/{unit}/named", self.sandbox.wall), None, Some(&body))
    }

    /// What `unit` holds in `currency`: its balance and the transaction that made it, or none when it never held value in it.
    fn holding(&self, unit: Uuid, currency: &str) -> Result<Option<(i64, String)>, String> {
        let read = self.read(unit)?;
        let measure = Names::of(self.project.wall).measure(currency).map_err(shown)?.to_string();
        let holdings = read.body.get("holdings").and_then(Value::as_array).ok_or_else(|| format!("no holdings in {read:?}"))?;
        let found = holdings.iter().find(|each| each.get("measure").and_then(Value::as_str) == Some(measure.as_str()));
        match found {
            None => Ok(None),
            Some(each) => {
                let balance = each.get("balance").and_then(Value::as_i64).ok_or_else(|| format!("no balance in {each:?}"))?;
                let transaction = each.get("transaction").and_then(Value::as_str).ok_or_else(|| format!("no transaction in {each:?}"))?;
                Ok(Some((balance, String::from(transaction))))
            }
        }
    }

    /// The unit must hold exactly `balance` in `currency`.
    fn holds(&self, unit: Uuid, currency: &str, balance: i64) -> Result<(), String> {
        match self.holding(unit, currency)? {
            Some((held, _transaction)) if held == balance => Ok(()),
            other => Err(format!("want {balance} {currency}, got {other:?}")),
        }
    }

    /// The unit must never have held value in `currency`.
    fn holds_none(&self, unit: Uuid, currency: &str) -> Result<(), String> {
        match self.holding(unit, currency)? {
            None => Ok(()),
            Some(held) => Err(format!("want no holding in {currency}, got {held:?}")),
        }
    }
}

/// The deploy declares each currency the kinds name in the wall once, by its own act, and a second deploy of the same file finds nothing to
/// sign: the plan is read from the wall's records.
#[test]
fn correct_a_deploy_declares_the_currencies_in_the_wall_once() -> Result<(), String> {
    let bank = Bank::made()?;
    let again = bank.deployer().run(&bank_file())?;
    match again.as_slice() {
        [answer] if answer.done() && answer.applied().is_empty() && answer.next().is_empty() => Ok(()),
        other => Err(format!("want one answer, done, nothing applied, got {other:?}")),
    }
}

/// A transfer written by the currency's name is applied, and the unit's read shows what each unit holds: the amount raised on the one it
/// reaches and lowered on the one it leaves, each holding with the transaction that made it.
#[test]
fn correct_a_transfer_is_applied_and_the_holdings_read_back() -> Result<(), String> {
    let bank = Bank::made()?;
    let (source, alice) = (bank.start("Source")?, bank.start("Account")?);
    bank.holds_none(alice, "KRW")?;
    let moved = bank.moving(&[("KRW", 1000, source, alice)])?;
    let transaction = moved.applied("a transfer of 1000 won")?.to_string();
    bank.holds(alice, "KRW", 1000)?;
    bank.holds(source, "KRW", -1000)?;
    match bank.holding(alice, "KRW")? {
        Some((_balance, made)) if made == transaction => Ok(()),
        other => Err(format!("want the holding made by {transaction}, got {other:?}")),
    }
}

/// Several moves in one act, in two currencies, are applied whole: every unit holds the sum of the moves that reach it less those that
/// leave it, in each currency, and the currencies never combine.
#[test]
fn atomic_several_moves_in_one_act_are_applied_whole() -> Result<(), String> {
    let bank = Bank::made()?;
    let (source, alice, bob) = (bank.start("Source")?, bank.start("Account")?, bank.start("Account")?);
    let _funded = bank.moving(&[("KRW", 1000, source, alice)])?.applied("alice funded")?;
    let _moved = bank.moving(&[("KRW", 300, alice, bob), ("USD", 50, source, bob)])?.applied("two moves in two currencies")?;
    bank.holds(alice, "KRW", 700)?;
    bank.holds(bob, "KRW", 300)?;
    bank.holds(bob, "USD", 50)?;
    bank.holds(source, "KRW", -1000)?;
    bank.holds(source, "USD", -50)?;
    bank.holds_none(alice, "USD")
}

/// Several moves in one act, one of which takes a holding below zero where the unit may not owe, are refused whole with the engine's code:
/// the move that was good on its own is not applied, and the holdings are what they were.
#[test]
fn atomic_several_moves_in_one_act_are_refused_whole() -> Result<(), String> {
    let bank = Bank::made()?;
    let (source, alice, bob) = (bank.start("Source")?, bank.start("Account")?, bank.start("Account")?);
    let _funded = bank.moving(&[("KRW", 1000, source, alice)])?.applied("alice funded")?;
    bank.moving(&[("KRW", 100, alice, bob), ("KRW", 5000, alice, bob)])?.refused(409, BELOW_ZERO, "alice moves more than she holds")?;
    bank.holds(alice, "KRW", 1000)?;
    bank.holds_none(bob, "KRW")
}

/// A transfer that takes a holding below zero where the kind's sides do not let the unit owe is refused JG312, and one that lifts it above
/// zero where they do not let it hold is refused JG313.
#[test]
fn correct_a_move_past_the_sides_of_a_kind_is_refused() -> Result<(), String> {
    let bank = Bank::made()?;
    let (source, alice, bob) = (bank.start("Source")?, bank.start("Account")?, bank.start("Account")?);
    bank.moving(&[("KRW", 5, alice, bob)])?.refused(409, BELOW_ZERO, "an account that may not owe pays with nothing")?;
    let _funded = bank.moving(&[("KRW", 10, source, alice)])?.applied("alice funded")?;
    let empty_source = bank.start("Source")?;
    bank.moving(&[("KRW", 5, alice, empty_source)])?.refused(409, ABOVE_ZERO, "a source that may not hold is paid with nothing owed")?;
    bank.holds(alice, "KRW", 10)?;
    bank.holds_none(bob, "KRW")
}

/// A measure the unit's kind does not declare is refused JG1212, a unit whose kind declares no value JG313, and a measure the wall does
/// not declare JG068.
#[test]
fn correct_a_measure_the_kind_or_the_wall_does_not_declare_is_refused() -> Result<(), String> {
    let bank = Bank::made()?;
    let (source, won_only, plain) = (bank.start("Source")?, bank.start("WonOnly")?, bank.start("Plain")?);
    bank.moving(&[("USD", 10, source, won_only)])?.refused(409, MEASURE_NOT_IN_KIND, "dollars to an account that holds won only")?;
    // A kind that declares no value has both sides closed (rule 4), so the engine refuses what a holding above zero would be, JG313.
    bank.moving(&[("KRW", 10, source, plain)])?.refused(409, ABOVE_ZERO, "won to a kind that declares no value")?;
    bank.moving(&[("EUR", 10, source, won_only)])?.refused(409, MEASURE_NOT_DECLARED, "a currency no declaration of the wall holds")?;
    bank.holds_none(won_only, "KRW")
}

/// An ask that moves value carries a custom key (founder-rulings.md#transaction, 2026-11-11, answer 4), which the body form of an act cannot
/// carry: a body that moves value is refused JG414, so value moves as a signed command.
#[test]
fn correct_a_body_that_moves_value_carries_no_custom_key_and_is_refused() -> Result<(), String> {
    let bank = Bank::made()?;
    let (source, alice) = (bank.start("Source")?, bank.start("Account")?);
    let measure = Names::of(bank.project.wall).measure("KRW").map_err(shown)?;
    let body = Bank::body("moves value", "transfers", json!([{"measure": measure.to_string(), "amount": 10, "from": source.to_string(), "to": alice.to_string()}]));
    bank.sandbox.act_text(&bank.server, &body.to_string(), Operation::Move)?.refused(409, VALUE_WITHOUT_KEY, "a body that moves value")?;
    bank.holds_none(alice, "KRW")
}

/// The holdings are a read of the wall's own record: a read whose names are not the ones its proof signed is refused JG411, as every read is.
#[test]
fn enforced_the_holdings_read_needs_the_wall_keys_proof() -> Result<(), String> {
    let bank = Bank::made()?;
    let unit = bank.start("Account")?;
    let proof = bank.sandbox.proof_json(Asked::Looked.listing(unit, &[]).map_err(shown)?)?;
    let altered = json!({"project": bank.project.wall.to_string(), "names": ["status"], "proof": proof});
    bank.server.send("POST", &format!("/v1/walls/{}/units/{unit}/named", bank.sandbox.wall), None, Some(&altered))?.refused(403, "JG411", "a read whose names are not the ones signed")
}
