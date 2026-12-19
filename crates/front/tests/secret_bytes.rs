//! The developer's secret and its place, written for the SDK to read (ADR 0005 sections 4 and 5; the SDK's byte check, beside bytes_rules.rs):
//! secrets made by `keys::Secret` from fixed seeds and ids, in the text the front shows once, each with the fields it was made from and the
//! place the front answers for its key (`PlaceAnswer`, `GET /v1/keys/{key}/place`: the key's name from `Environment::key_name`, its
//! environment's word from `Target::word`). Written to the folder `JOWGIK_BYTES_DIR` names as `secrets.json`; the SDK's test
//! (sdk/typescript/test/secret.test.ts) parses each text and holds every field equal. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), String>`.

use base::id::Uuid;
use serve::deploy::Target;
use serve::keys::Secret;
use contract::secret;
use contract::wire::Environment;
use serde_json::{Value, json};
use std::path::PathBuf;
use zeroize::Zeroizing;

fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

fn folder() -> Result<PathBuf, String> {
    std::env::var("JOWGIK_BYTES_DIR").map(PathBuf::from).map_err(|why| format!("JOWGIK_BYTES_DIR is not set ({why}): run these tests with sdk/typescript/scripts/test.sh"))
}

const fn fixed(n: u128) -> Uuid {
    Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0000 | n)
}

fn seed_from(first: u8) -> Result<Zeroizing<[u8; secret::BYTES]>, String> {
    let mut seed = Zeroizing::new([0_u8; secret::BYTES]);
    for (at, byte) in seed.iter_mut().enumerate() {
        *byte = first.wrapping_add(u8::try_from(at).map_err(shown)?.wrapping_mul(37));
    }
    Ok(seed)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// One secret of `target` and what it was made from, with the place the front answers for its key; the environment's wall is in the answer
/// when `founded`.
fn made(first: u8, target: Target, environment: Environment, number: u128, founded: bool) -> Result<Value, String> {
    let (wall, origin, key) = (fixed(number), fixed(number.wrapping_add(1_000)), fixed(number.wrapping_add(2_000)));
    let (project_agent, environment_wall, environment_agent) = (fixed(number.wrapping_add(3_000)), fixed(number.wrapping_add(4_000)), fixed(number.wrapping_add(5_000)));
    let seed = seed_from(first)?;
    let held = hex(seed.as_slice());
    let text = Secret::of(seed, wall, origin, key).shown();
    let name = environment.key_name(key).map_err(shown)?;
    let mut place = json!({
        "key": key.to_string(),
        "name": name,
        "environment": target.word(),
        "origin": origin.to_string(),
        "project": {"wall": wall.to_string(), "agent": project_agent.to_string()},
    });
    if founded {
        let home = json!({"wall": environment_wall.to_string(), "agent": environment_agent.to_string()});
        let _earlier = place.as_object_mut().ok_or("the place is not an object")?.insert(String::from("environment_wall"), home);
    }
    Ok(json!({
        "secret": text.as_str(),
        "seed": held,
        "wall": wall.to_string(),
        "origin": origin.to_string(),
        "key": key.to_string(),
        "place": place,
    }))
}

/// A sandbox secret whose environment wall is founded and a production secret whose wall is not, as the front answers each, and the
/// engine's own parse of each text giving back the ids it was made from.
#[test]
fn correct_the_secrets_and_their_places_are_written_for_the_sdk_to_equal() -> Result<(), String> {
    let written = vec![made(1, Target::Sandbox, Environment::Sandbox, 0x10, true)?, made(90, Target::Production, Environment::Live, 0x20, false)?];
    for each in &written {
        let text = each.get("secret").and_then(Value::as_str).ok_or("no secret in the fixture")?;
        let parsed = Secret::parse(text).map_err(shown)?;
        let id_of = |name: &str| each.get(name).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("no {name} in the fixture"));
        if parsed.wall().to_string() != id_of("wall")? || parsed.origin().to_string() != id_of("origin")? || parsed.key().to_string() != id_of("key")? {
            return Err(String::from("the engine's parse of a secret gives other ids than it was made from"));
        }
    }
    std::fs::write(folder()?.join("secrets.json"), Value::Array(written).to_string()).map_err(shown)
}
