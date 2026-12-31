//! The bytes the engine writes for a grant given within a scope, which the SDKs also write (ADR 0009; ADR 0005 section 4): a signed command
//! that creates one grant for one holder, once open, once within each clause the engine holds, once within all four, and once for a read
//! within a fields clause, by a key of a fixed secret under fixed ids. The test writes them, with the inputs each was made from and the
//! transaction ids the engine issued, to the folder `JOWGIK_BYTES_DIR` names; each SDK's own test reads that file, states the same scopes
//! and holds its scope, its hash and its command equal to these byte for byte. Nothing the SDKs are held to is typed by hand. Tests use no
//! assert macro (clippy.toml): each returns `Result<(), Failure>`.

use action::operation::Operation;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use contract::place::{KeyIds, Place};
use contract::wire::base64;
use engine::command::{Command, NewGrant};
use engine::grant::{Clause, Clauses};
use node::link::Named;
use operators::rule::{Holder, Operand, Operator, Rule};
use operators::value::Value;
use serde_json::{Value as Json, json};
use std::path::PathBuf;
use support::failure::Failure;
use trigger::key::OriginKey;

/// The folder the run writes its files to, named by the environment: a run without it fails, naming the variable, which
/// sdk/typescript/scripts/test.sh sets.
fn folder() -> Result<PathBuf, Failure> {
    std::env::var("JOWGIK_BYTES_DIR").map(PathBuf::from).map_err(|why| Failure::variable("JOWGIK_BYTES_DIR", why))
}

/// A fixed id: a version 7 id of a fixed time and the number `n`.
const fn fixed(n: u128) -> Uuid {
    Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0000 | n)
}

/// The secret of the fixed key: 32 bytes of 7.
const SECRET: [u8; 32] = [7; 32];

/// The holder of every grant of the test.
const HOLDER: Uuid = fixed(0x35);

/// Each clause the engine holds, with the input an SDK states it from. The ids of the fields clause are given out of order and one of
/// them twice, as a developer may give them; the engine holds them as a set.
fn clauses() -> Result<Vec<(Clause, Json)>, Failure> {
    let (first, second, measure) = (fixed(0x36), fixed(0x37), fixed(0x38));
    let studio = Rule::declared(
        Operand::Fact { holder: Holder::Unit, attribute: first, fact_type: FactType::Text },
        Operator::Equal,
        Operand::Constant(Value::fact(FactValue::text("A")?)),
    )?;
    Ok(vec![
        (Clause::Kind(String::from("Booking")), json!({"clause": "kind", "kind": "Booking"})),
        (Clause::Fields([first, second].into()), json!({"clause": "fields", "fields": [{"value": second.to_string()}, {"value": first.to_string()}, {"value": second.to_string()}]})),
        (Clause::Holds(studio), json!({"clause": "holds", "attribute": first.to_string(), "text": "A"})),
        (Clause::Moves { measure, at_most: 5_000 }, json!({"clause": "moves", "measure": measure.to_string(), "at_most": 5_000_i64})),
    ])
}

/// The command that gives `HOLDER` the grant of `operation` within `stated`, signed by the fixed key, and the inputs it was made from.
fn given(operation: &Operation, stated: &[(Clause, Json)]) -> Result<Json, Failure> {
    let place = Place::new(fixed(0x30), KeyIds::new(fixed(0x31), fixed(0x32), fixed(0x33)), Operation::Grant.action()?);
    let ids = place.key();
    let key = OriginKey::new(|named| ids.named(named), &SECRET)?;
    let signer = place.signer(key, fixed(0x34))?;
    let grant = stated.iter().fold(NewGrant::new(operation.clone(), &Named::Unit(HOLDER)), |grant, (clause, _input)| grant.within(clause.clone()));
    let scope = stated.iter().fold(Clauses::open(), |scope, (clause, _input)| scope.within(clause.clone()));
    let command = Command::new(signer, String::from("gives a grant within a scope"), Vec::new())?.creating_grant(&grant)?;
    Ok(json!({
        "operation": operation.number(),
        "clauses": stated.iter().map(|(_clause, input)| input.clone()).collect::<Vec<Json>>(),
        "transaction": command.transaction().to_string(),
        "scope": base64(&scope.encode()),
        "hash": base64(&command.presented_hash()?),
        "command": base64(&command.encode()?),
    }))
}

/// The grants, each made by the engine, written for the SDKs to equal.
#[test]
fn the_grants_within_a_scope_are_written_for_the_sdks_to_equal() -> Result<(), Failure> {
    let every = clauses()?;
    let mut grants = vec![given(&Operation::State, &[])?, given(&Operation::State, &every)?];
    for one in &every {
        grants.push(given(&Operation::State, std::slice::from_ref(one))?);
        if matches!(one, (Clause::Fields(_), _)) {
            grants.push(given(&Operation::Read, std::slice::from_ref(one))?);
        }
    }
    let written = json!({
        "wall": fixed(0x30).to_string(),
        "origin": fixed(0x31).to_string(),
        "key": fixed(0x32).to_string(),
        "agent": fixed(0x33).to_string(),
        "claim": fixed(0x34).to_string(),
        "action": Operation::Grant.action()?.to_string(),
        "holder": HOLDER.to_string(),
        "secret": base64(&SECRET),
        "reason": "gives a grant within a scope",
        "grants": grants,
    });
    let file = folder()?.join("grant_scopes.json");
    std::fs::write(&file, written.to_string()).map_err(|why| Failure::file(&file, why))
}
