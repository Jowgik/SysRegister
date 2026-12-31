//! The developer's secret and its place, written for the SDK to read (ADR 0005 sections 4 and 5; the SDK's byte check, beside `bytes_rules.rs`):
//! secrets made by `keys::Secret` from fixed seeds and ids, in the text the front shows once, each with the fields it was made from and the
//! place the front answers for its key (`PlaceAnswer`, `GET /v1/keys/{key}/place`: the key's name from `Environment::key_name`, its
//! environment's word from `Target::word`). Written to the folder `JOWGIK_BYTES_DIR` names as `secrets.json`; the SDK's test
//! (sdk/typescript/test/secret.test.ts) parses each text and holds every field equal. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), Failure>`.

use base::id::Uuid;
use serve::deploy::Target;
use serve::keys::{HomeAnswer, PlaceAnswer, Secret};
use contract::secret;
use contract::wire::Environment;
use serde_json::{Value, json};
use std::path::PathBuf;
use support::failure::Failure;
use zeroize::Zeroizing;

/// The folder the run writes its files to, which sdk/typescript/scripts/test.sh names in the variable.
fn folder() -> Result<PathBuf, Failure> {
    std::env::var("JOWGIK_BYTES_DIR").map(PathBuf::from).map_err(|why| Failure::variable("JOWGIK_BYTES_DIR", why))
}

const fn fixed(n: u128) -> Uuid {
    Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0000 | n)
}

fn seed_from(first: u8) -> Result<Zeroizing<[u8; secret::BYTES]>, Failure> {
    let mut seed = Zeroizing::new([0_u8; secret::BYTES]);
    for (at, byte) in seed.iter_mut().enumerate() {
        let step = u32::try_from(at)?.checked_mul(37).ok_or_else(|| Failure::overflow("a seed's step"))?;
        let sum = u32::from(first).checked_add(step).ok_or_else(|| Failure::overflow("a seed's byte"))?;
        *byte = u8::try_from(sum.rem_euclid(256))?;
    }
    Ok(seed)
}

fn hex(bytes: &[u8]) -> String {
    let pairs: Vec<String> = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    pairs.concat()
}

/// One secret of `target` and what it was made from, with the place the front answers for its key; the environment's wall is in the answer
/// when `founded`.
fn made(first: u8, target: &Target, environment: &Environment, number: u128, founded: bool) -> Result<Value, Failure> {
    let after = |step: u128| number.checked_add(step).map(fixed).ok_or_else(|| Failure::overflow("an id's number"));
    let (wall, origin, key) = (fixed(number), after(1_000)?, after(2_000)?);
    let (project_agent, environment_wall, environment_agent) = (after(3_000)?, after(4_000)?, after(5_000)?);
    let seed = seed_from(first)?;
    let held = hex(seed.as_slice());
    let text = Secret::of(seed, wall, origin, key).shown();
    let place = PlaceAnswer {
        key: key.to_string(),
        name: Some(format!("the {} key", target.word())),
        key_name: environment.key_name(key)?,
        reason: Some(String::from("signs as read-write")),
        developer: Some(after(6_000)?.to_string()),
        tag: Some(String::from("service")),
        role: Some(String::from("read-write")),
        environment: String::from(target.word()),
        origin: origin.to_string(),
        product: after(7_000)?.to_string(),
        project: HomeAnswer { wall: wall.to_string(), agent: project_agent.to_string() },
        environment_wall: founded.then(|| HomeAnswer { wall: environment_wall.to_string(), agent: environment_agent.to_string() }),
    };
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
fn correct_the_secrets_and_their_places_are_written_for_the_sdk_to_equal() -> Result<(), Failure> {
    let written = vec![made(1, &Target::Sandbox, &Environment::Sandbox, 0x10, true)?, made(90, &Target::Production, &Environment::Live, 0x20, false)?];
    for each in &written {
        let text = each.get("secret").and_then(Value::as_str).ok_or_else(|| Failure::missing("secret", each))?;
        let parsed = Secret::parse(text)?;
        let id_of = |name: &'static str| each.get(name).and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing(name, each));
        if parsed.wall().to_string() != id_of("wall")? || parsed.origin().to_string() != id_of("origin")? || parsed.key().to_string() != id_of("key")? {
            return Err(Failure::unequal("the ids a secret was made from, as the engine parses it", each, &(parsed.wall(), parsed.origin(), parsed.key())));
        }
    }
    let file = folder()?.join("secrets.json");
    std::fs::write(&file, Value::Array(written).to_string()).map_err(|why| Failure::file(&file, why))
}
