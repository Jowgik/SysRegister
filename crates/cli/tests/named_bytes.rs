//! The bytes of a declaring act that states a fact with its name (ADR 0005 section 5; founder, 2026-11-27, on the portal showing raw
//! attribute ids): the engine's case 4 of a stored command's declaration, beside the case 1 a fact declared without a name keeps. The
//! first test holds the engine to its own bytes: a named declaration written and read back keeps its name, and the same declaration
//! without one is written as it always was. The second writes the act, signed by a key of a fixed secret under fixed ids, to the folder
//! `JOWGIK_BYTES_DIR` names, as `bytes.rs` writes the founding act, for the TypeScript SDK's own test to write the same act from the
//! same inputs and hold its bytes equal to these byte for byte. Nothing the SDK is held to is typed by hand. Tests use no assert macro
//! (clippy.toml): each returns `Result<(), Failure>`.

use base::id::Uuid;
use engine::command::{Command, Declare, DeclaringCommand};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::declaration::format;
use engine::declaration::name::stated;
use contract::place::{KeyIds, Place};
use contract::wire::base64;
use serde_json::json;
use std::path::PathBuf;
use support::failure::Failure;
use trigger::claim::Signer;
use trigger::key::OriginKey;

/// A fixed id: a version 7 id of a fixed time and the number `n`.
const fn fixed(n: u128) -> Uuid {
    Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0000 | n)
}

/// The secret of the fixed key: 32 bytes of 7.
const SECRET: [u8; 32] = [7; 32];

/// The attribute the act declares.
const ATTRIBUTE: u128 = 0x30;

/// The name the act states for it.
const NAME: &str = "title";

/// The signer of the fixed key at the fixed place.
fn signer() -> Result<Signer, Failure> {
    let place = Place::new(fixed(0x10), KeyIds::new(fixed(0x11), fixed(0x12), fixed(0x15)), fixed(0x13));
    let ids = place.key();
    let key = OriginKey::new(|named| ids.named(named), &SECRET)?;
    Ok(place.signer(key, fixed(0x14))?)
}

/// The declaration of the fixed attribute: a text of one to forty letters and spaces, any value, a start need not state it.
fn declaration() -> Result<FactDeclaration, Failure> {
    Ok(FactDeclaration::of(fixed(ATTRIBUTE), &StatedLimits::text(1, 40, format::every()))?)
}

/// The declaring act of `declared`, signed by the fixed key.
fn act(declared: FactDeclaration) -> Result<Command, Failure> {
    let declaring = DeclaringCommand::new(signer()?, String::from("declares the facts of the definitions"))?.declaring(Declare::Fact(declared));
    Ok(Command::from(declaring))
}

/// A fact declared with a name is read back from its stored bytes with the name and the same declaration; the same fact declared
/// without one is read back with none, and its bytes do not hold the name.
#[test]
fn correct_a_named_declaration_is_written_under_its_own_case_and_read_back() -> Result<(), Failure> {
    let named = act(declaration()?.named(NAME)?)?;
    let bare = act(declaration()?)?;
    let (named_bytes, bare_bytes) = (named.encode()?, bare.encode()?);
    let (read_named, read_bare) = (Command::decode(&named_bytes)?, Command::decode(&bare_bytes)?);
    if stated(&read_named) != vec![(fixed(ATTRIBUTE), NAME)] {
        return Err(Failure::unequal("the name read back", &vec![(fixed(ATTRIBUTE), NAME)], &stated(&read_named)));
    }
    if !stated(&read_bare).is_empty() {
        return Err(Failure::unequal("the names of a declaration stated without one", &[(); 0], &stated(&read_bare)));
    }
    let held = |bytes: &[u8]| bytes.windows(NAME.len()).any(|window| window == NAME.as_bytes());
    if !held(&named_bytes) || held(&bare_bytes) {
        return Err(Failure::unequal("the name held by the named act's bytes and by the bare act's", &(true, false), &(held(&named_bytes), held(&bare_bytes))));
    }
    let again = named.encode()?;
    if again != named_bytes {
        return Err(Failure::unequal("the bytes of the same act written twice", &named_bytes, &again));
    }
    Ok(())
}

/// The folder the run writes its files to, named by the environment: a run without it fails, naming the variable, which
/// sdk/typescript/scripts/test.sh sets.
fn folder() -> Result<PathBuf, Failure> {
    std::env::var("JOWGIK_BYTES_DIR").map(PathBuf::from).map_err(|why| Failure::variable("JOWGIK_BYTES_DIR", why))
}

/// The declaring act of the fixed attribute with its name, signed by the fixed key under fixed ids, written for the SDK to equal.
#[test]
fn the_named_declaring_act_is_written_for_the_sdk_to_equal() -> Result<(), Failure> {
    let command = act(declaration()?.named(NAME)?)?;
    let public = OriginKey::public_of(&SECRET)?;
    let written = json!({
        "wall": fixed(0x10).to_string(),
        "origin": fixed(0x11).to_string(),
        "key": fixed(0x12).to_string(),
        "action": fixed(0x13).to_string(),
        "claim": fixed(0x14).to_string(),
        "agent": fixed(0x15).to_string(),
        "attribute": fixed(ATTRIBUTE).to_string(),
        "name": NAME,
        "transaction": command.transaction().to_string(),
        "reason": "declares the facts of the definitions",
        "secret": base64(&SECRET),
        "public": base64(&public),
        "command": base64(&command.encode()?),
    });
    let file = folder()?.join("named-declaring.json");
    std::fs::write(&file, written.to_string()).map_err(|why| Failure::file(&file, why))
}
