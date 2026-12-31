//! The bytes the engine writes for a call of an operation kind, which the SDKs also write (ADR 0004; founder, 2026-12-01: "yes. transfer is
//! an act, no?"): a signed command that calls `PaySale` at a version with two arguments and two units handed in, by a key of a fixed secret
//! under fixed ids. The test writes them, with the ids the engine issued while it made them (the transaction's), to the folder
//! `JOWGIK_BYTES_DIR` names; each SDK's own test reads that file, writes the same command from the same inputs and holds its hash and its
//! bytes equal to these byte for byte. Nothing the SDKs are held to is typed by hand: the expected bytes are what this run wrote. Tests
//! use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use action::operation::Operation;
use base::fact::FactValue;
use base::id::Uuid;
use engine::command::Command;
use contract::place::{KeyIds, Place};
use contract::wire::base64;
use serde_json::json;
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

/// The call command of a fixed wall, signed by the fixed key under fixed ids, as the SDK's `signCommand` makes it for a call.
#[test]
fn the_call_command_is_written_for_the_sdks_to_equal() -> Result<(), Failure> {
    let (wall, origin, key_id, agent, claim) = (fixed(0x20), fixed(0x21), fixed(0x22), fixed(0x23), fixed(0x24));
    let (payer, till) = (fixed(0x25), fixed(0x26));
    let action = Operation::Start.action()?;
    let place = Place::new(wall, KeyIds::new(origin, key_id, agent), action);
    let ids = place.key();
    let key = OriginKey::new(|named| ids.named(named), &SECRET)?;
    let signer = place.signer(key, claim)?;
    let label = FactValue::text("sale 1")?;
    let price = FactValue::amount(25_000)?;
    let ratio = FactValue::decimal(1250, 2)?;
    let command = Command::new(signer, String::from("calls PaySale"), Vec::new())?
        .calling_handing("PaySale", 3, Operation::Start, &[("label", label), ("price", price), ("ratio", ratio)], &[("payer", payer), ("till", till)])?;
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
        "reason": "calls PaySale",
        "secret": base64(&SECRET),
        "public": base64(&public),
        "kind": "PaySale",
        "version": 3_i64,
        "grant": 1_i64,
        "label": "sale 1",
        "price": 25_000_i64,
        "ratio_units": 1250_i64,
        "ratio_scale": 2_i64,
        "payer": payer.to_string(),
        "till": till.to_string(),
        "hash": base64(&command.presented_hash()?),
        "command": base64(&bytes),
    });
    let file = folder()?.join("call_command.json");
    std::fs::write(&file, written.to_string()).map_err(|why| Failure::file(&file, why))
}
