//! What a publishable key does on a wall: nothing. Its act and its read are refused by the wall's own keys with the engine's code, on
//! the project wall, the sandbox wall and the live wall alike, while the developer's secret acts and reads there, so the refusal is the
//! key's. The wall's key rows never hold it.

use crate::harness::{Developer, Reply, Server, Where, shown};
use crate::product::{Product, SECOND_FACTOR, passed_now};
use base::id::{self, Uuid};
use engine::command::{Command, Starting};
use contract::founding::Founder;
use serve::keys::{KeyKind, Secret};
use contract::place::{KeyIds, Place};
use contract::state::State;
use contract::wire::{Asked, Environment, ProofBody};
use serde_json::Value;
use trigger::claim::{Claim, Custom, Signer};

/// The code the engine refuses a claim of a key the wall does not hold with.
const KEY_UNKNOWN: &str = "JG405";

/// The product's publishable key of `which`.
fn publishable(made: &Product, which: &str) -> Result<Secret, String> {
    let text = made.created.object("keys", "the product made")?.get("publishable").and_then(|both| both.get(which)).and_then(|each| each.get("publishable")).and_then(Value::as_str).ok_or_else(|| format!("no publishable {which} key"))?;
    Secret::parse_as(text, KeyKind::Publishable).map_err(shown)
}

/// The signer of `key` at `at`, as a developer's key signs there.
fn signer(key: &Secret, at: Where) -> Result<Signer, String> {
    Place::new(at.wall, KeyIds::new(key.origin(), key.key(), at.agent), id::issue()).signer(key.signing(at.agent).map_err(shown)?, id::issue()).map_err(shown)
}

/// A start of a unit of the project's Agent kind, signed by `key` at `at`.
fn start(signer: Signer, project: Uuid) -> Result<Command, String> {
    let starting = Starting::of_version(&Founder::agent_kind(project).map_err(shown)?).map_err(shown)?.stating(State::Active.stated().map_err(shown)?);
    Ok(Command::new(signer, String::from("starts a unit"), Vec::new()).map_err(shown)?.starting(starting))
}

/// A read of the wall's kinds at `at` signed by `key`.
fn kinds(server: &Server, key: &Secret, at: Where) -> Result<Reply, String> {
    let signing = key.signing(at.agent).map_err(shown)?;
    let place = Place::new(at.wall, KeyIds::new(key.origin(), key.key(), at.agent), id::issue());
    let made = id::issue();
    let received = Claim::new(&signing, |name| place.named(made, name), Asked::Kinds.hash(at.wall).map_err(shown)?, Custom::Absent).map_err(shown)?.sign(&signing).map_err(shown)?;
    server.send("GET", &format!("/v1/walls/{}/kinds", at.wall), Some(&ProofBody::shown(&received)), None)
}

/// A publishable key's act is refused with the engine's code on the project wall and on the sandbox wall, and the developer's secret's
/// start on the same sandbox wall applies.
#[test]
fn enforced_an_act_signed_by_a_publishable_key_is_refused_by_the_engine() -> Result<(), String> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let _sandbox_wall = made.sandbox(&server)?;
    let text = made.secret("sandbox")?;
    let developer = Developer::of(&server, &text)?;
    let _applied = developer.act(&server, developer.wall()?, &start(developer.signer(developer.wall()?)?, made.project)?)?.applied("the developer's own start on the sandbox wall")?;
    let key = publishable(&made, "sandbox")?;
    if key.key() == developer.key() {
        return Err(String::from("want the publishable key's id apart from the developer's"));
    }
    for (what, at) in [("the project wall", developer.project.clone()), ("the sandbox wall", developer.wall()?)] {
        developer.act(&server, at.clone(), &start(signer(&key, at)?, made.project)?)?.refused(403, KEY_UNKNOWN, &format!("a publishable key's act on {what}"))?;
    }
    Ok(())
}

/// A publishable key's read is refused with the engine's code on the project wall and on the sandbox wall, the key made for the other
/// environment included; the developer's secret reads the same walls, so the refusal is the key's, and nothing a wall holds, a
/// sensitive value among it, is answered to it.
#[test]
fn private_a_publishable_key_reads_nothing_of_any_wall() -> Result<(), String> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let _sandbox_wall = made.sandbox(&server)?;
    let developer = Developer::of(&server, &made.secret("sandbox")?)?;
    for (what, at) in [("the project wall", developer.project.clone()), ("the sandbox wall", developer.wall()?)] {
        let proof = ProofBody::shown(&developer.proof(at.clone(), Asked::Kinds.hash(at.wall).map_err(shown)?, id::issue())?);
        let read = server.send("GET", &format!("/v1/walls/{}/kinds", at.wall), Some(&proof), None)?;
        if read.status != 200 {
            return Err(format!("the developer's secret reading the kinds of {what}: want 200, got {read:?}"));
        }
        for which in ["sandbox", "production"] {
            kinds(&server, &publishable(&made, which)?, at.clone())?.refused(403, KEY_UNKNOWN, &format!("the publishable {which} key's read of {what}"))?;
        }
    }
    Ok(())
}

/// A publishable key cannot end or begin keys: on the live wall its key act is refused as the key of no such wall, with or without
/// the portal's second factor, since a factor is not required (founder, 2026-11-27: "stripe and polar handle money and yet don't
/// require authenticator. we just provide dn") and is no grant either way (founder, 2026-11-28: "yes to three").
#[test]
fn enforced_a_publishable_keys_key_act_on_the_live_wall_is_refused_with_or_without_the_second_factor() -> Result<(), String> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let live = made.live(&server)?;
    let developer = Developer::of(&server, &made.secret("production")?)?;
    let at = developer.wall()?;
    if at.wall != live {
        return Err(format!("want the production key's wall to be the live wall {live}, got {}", at.wall));
    }
    let key = publishable(&made, "production")?;
    let ends = Command::new(signer(&key, at.clone())?, String::from("ends a key"), Vec::new()).map_err(shown)?.ending_key(key.key());
    let unfactored = developer.act(&server, at.clone(), &ends)?;
    unfactored.refused(403, KEY_UNKNOWN, "the publishable key's key act on the live wall with no second factor")?;
    if unfactored.body.get("code").and_then(serde_json::Value::as_str) == Some(SECOND_FACTOR) {
        return Err(String::from("no act is refused for want of a second factor any more"));
    }
    let ends = Command::new(signer(&key, at.clone())?, String::from("ends a key"), Vec::new()).map_err(shown)?.ending_key(key.key());
    developer.act_factored(&server, at.clone(), &ends, passed_now(&server, at.wall)?)?.refused(403, KEY_UNKNOWN, "the publishable key's key act on the live wall with the second factor")
}

/// No wall's key rows hold a publishable key: neither the project wall's nor the sandbox wall's begins it.
#[test]
fn enforced_no_wall_holds_a_publishable_key() -> Result<(), String> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let sandbox = made.sandbox(&server)?;
    for (what, wall, environment) in [("the project wall", made.project, Environment::Live), ("the sandbox wall", sandbox, Environment::Sandbox)] {
        let rows = server.rows(wall, environment)?;
        for which in ["sandbox", "production"] {
            let key = publishable(&made, which)?.key();
            if rows.begun.contains(&key) || rows.set.named(key).is_ok() {
                return Err(format!("{what}: want the publishable {which} key {key} begun on no wall, got {:?}", rows.begun));
            }
        }
    }
    Ok(())
}
