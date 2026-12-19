//! The bytes of a declaring act that states a fact with its name (ADR 0005 section 5; founder, 2026-11-27, on the portal showing raw
//! attribute ids): the engine's case 4 of a stored command's declaration, beside the case 1 a fact declared without a name keeps. The
//! first test holds the engine to its own bytes: a named declaration written and read back keeps its name, and the same declaration
//! without one is written as it always was. The second writes the act, signed by a key of a fixed secret under fixed ids, to the folder
//! `JOWGIK_BYTES_DIR` names, as `bytes.rs` writes the founding act, for the TypeScript SDK's own test to write the same act from the
//! same inputs and hold its bytes equal to these byte for byte. Nothing the SDK is held to is typed by hand. Tests use no assert macro
//! (clippy.toml): each returns `Result<(), String>`.

use base::id::Uuid;
use engine::command::{Command, Declare, DeclaringCommand};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::declaration::format;
use engine::declaration::name::stated;
use contract::place::{KeyIds, Place};
use contract::wire::base64;
use serde_json::json;
use std::path::PathBuf;
use trigger::claim::Signer;
use trigger::key::OriginKey;

fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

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
fn signer() -> Result<Signer, String> {
    let place = Place::new(fixed(0x10), KeyIds::new(fixed(0x11), fixed(0x12), fixed(0x15)), fixed(0x13));
    let ids = place.key();
    let key = OriginKey::new(|named| ids.named(named), &SECRET).map_err(shown)?;
    place.signer(key, fixed(0x14)).map_err(shown)
}

/// The declaration of the fixed attribute: a text of one to forty letters and spaces, any value, a start need not state it.
fn declaration() -> Result<FactDeclaration, String> {
    FactDeclaration::of(fixed(ATTRIBUTE), &StatedLimits::text(1, 40, format::every())).map_err(shown)
}

/// The declaring act of `declared`, signed by the fixed key.
fn act(declared: FactDeclaration) -> Result<Command, String> {
    let declaring = DeclaringCommand::new(signer()?, String::from("declares the facts of the definitions")).map_err(shown)?.declaring(Declare::Fact(declared));
    Ok(Command::from(declaring))
}

/// A fact declared with a name is read back from its stored bytes with the name and the same declaration; the same fact declared
/// without one is read back with none, and its bytes do not hold the name.
#[test]
fn correct_a_named_declaration_is_written_under_its_own_case_and_read_back() -> Result<(), String> {
    let named = act(declaration()?.named(NAME).map_err(shown)?)?;
    let bare = act(declaration()?)?;
    let (named_bytes, bare_bytes) = (named.encode().map_err(shown)?, bare.encode().map_err(shown)?);
    let (read_named, read_bare) = (Command::decode(&named_bytes).map_err(shown)?, Command::decode(&bare_bytes).map_err(shown)?);
    if stated(&read_named) != vec![(fixed(ATTRIBUTE), NAME)] {
        return Err(format!("want the name {NAME} read back, got {:?}", stated(&read_named)));
    }
    if !stated(&read_bare).is_empty() {
        return Err(format!("want no name for a declaration stated without one, got {:?}", stated(&read_bare)));
    }
    let held = |bytes: &[u8]| bytes.windows(NAME.len()).any(|window| window == NAME.as_bytes());
    if !held(&named_bytes) || held(&bare_bytes) {
        return Err(String::from("want the name in the named act's bytes and in the bare act's none"));
    }
    if named.encode().map_err(shown)? != named_bytes {
        return Err(String::from("want the same bytes from the same act written twice"));
    }
    Ok(())
}

/// The folder the run writes its files to, named by the environment: a run without it fails, naming the variable.
fn folder() -> Result<PathBuf, String> {
    std::env::var("JOWGIK_BYTES_DIR").map(PathBuf::from).map_err(|why| format!("JOWGIK_BYTES_DIR is not set ({why}): run these tests with sdk/typescript/scripts/test.sh"))
}

/// The declaring act of the fixed attribute with its name, signed by the fixed key under fixed ids, written for the SDK to equal.
#[test]
fn the_named_declaring_act_is_written_for_the_sdk_to_equal() -> Result<(), String> {
    let command = act(declaration()?.named(NAME).map_err(shown)?)?;
    let public = OriginKey::public_of(&SECRET).map_err(shown)?;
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
        "command": base64(&command.encode().map_err(shown)?),
    });
    std::fs::write(folder()?.join("named-declaring.json"), written.to_string()).map_err(shown)
}
