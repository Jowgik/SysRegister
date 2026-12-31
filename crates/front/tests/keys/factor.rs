//! The portal's second factor still guards the Production key's beginning, which the front now makes itself: it is asked of the request
//! that begins the key on the project wall (a product's creation) and of the one that begins it on the live wall, before the wall is
//! founded, so a refusal founds nothing. The Sandbox key needs none. The bodies that name half a founding, or a live or sandbox wall
//! the front cannot yet found, and a developer who holds no key of the product, are refused with their codes.

use crate::harness::{Server, now};
use crate::product::{Product, Started, passed_now};
use base::id::{self, Uuid};
use contract::wire::Environment;
use serde_json::json;
use support::failure::Failure;

/// The code of a signature the key's bytes do not give.
const PROOF_DOES_NOT_MATCH: &str = "JG411";

/// The front's code of a wall body that names its founding command but not its first key.
const WALL_KEY_HALF: &str = "JG1537";

/// The front's code of a live or sandbox wall of a product's creation that names no key.
const WALL_FOUNDED_LATER: &str = "JG1538";

/// How long before now the stale factor was passed, in microseconds: six minutes, past the five a factor covers.
const SIX_MINUTES: i64 = 360_000_000;

/// A product's creation that sends no key needs no second factor (ADR 0005 section 2; founder, 2026-11-27): one that carries none, one
/// passed six minutes ago and one passed now each make the product with its keys on a wall of their own, and one the portal signed for
/// another wall is refused and founds nothing.
#[test]
fn correct_the_second_factor_is_not_needed_for_the_production_keys_beginning_on_the_project_wall() -> Result<(), Failure> {
    let server = Server::start()?;
    let started = Started::of(&server, "dev@example.test")?;
    let create = |project: Uuid, second| server.platform("POST", "/v1/platform/products", Some(&started.creation(&json!({"wall": project.to_string()}), second)));
    let refused_wall = server.issued(&Environment::Live)?;
    create(refused_wall, Some(passed_now(&server, id::issue())?))?.refused(403, PROOF_DOES_NOT_MATCH, "a creation with a second factor the portal signed for another wall")?;
    let bare = server.issued(&Environment::Live)?;
    let _none = create(bare, None)?.text("product", "a creation with no second factor")?;
    let old = server.issued(&Environment::Live)?;
    let stale = server.factor(old, now()?.checked_sub(SIX_MINUTES).ok_or_else(|| Failure::overflow("a time six minutes before now"))?)?;
    let _stale = create(old, Some(stale))?.text("product", "a creation with a second factor passed six minutes ago")?;
    let fresh = server.issued(&Environment::Live)?;
    let made = create(fresh, Some(passed_now(&server, fresh)?))?;
    let _product = made.text("product", "a creation with a second factor passed now")?;
    if made.body.get("publishable").is_none() {
        Ok(())
    } else {
        Err(Failure::unequal("publishable keys of a creation with a second factor passed now", "none", &fresh))
    }
}

/// The live wall's founding needs no second factor, for the Production key begun on it, nor does the Sandbox key's wall: the live wall
/// is founded with none, and the sandbox wall is founded with none.
#[test]
fn correct_the_second_factor_is_not_needed_for_the_production_keys_beginning_on_the_live_wall() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let _sandbox = made.sandbox(&server)?;
    let _signed = server.seal(made.project, &Environment::Live)?;
    let wall = server.issued(&Environment::Live)?;
    let path = format!("/v1/platform/products/{}/live", made.id);
    server.platform("POST", &path, Some(&made.live_body(wall, None)))?.text("live_wall", "a live wall with no second factor").map(|_wall| ())
}

/// A wall body that names its founding command but not its first key is refused whole; a live or sandbox wall of a product's creation
/// that names no key is refused, since the project is not sealed yet; and a developer other than the one whose keys the front made joins
/// the product's sandbox wall (founder, 2026-12-06: "no. team mates are needed on launch.").
#[test]
fn correct_a_wall_body_the_front_cannot_found_is_refused_with_its_code() -> Result<(), Failure> {
    let server = Server::start()?;
    let started = Started::of(&server, "first@example.test")?;
    let project = server.issued(&Environment::Live)?;
    let half = started.creation(&json!({"wall": project.to_string(), "command": "AAAA"}), Some(passed_now(&server, project)?));
    server.platform("POST", "/v1/platform/products", Some(&half))?.refused(400, WALL_KEY_HALF, "a project body with a command and no key")?;
    let later_wall = server.issued(&Environment::Live)?;
    let mut with_live = started.creation(&json!({"wall": project.to_string()}), Some(passed_now(&server, project)?));
    if let serde_json::Value::Object(fields) = &mut with_live {
        let _earlier = fields.insert(String::from("live"), json!({"wall": later_wall.to_string()}));
    }
    server.platform("POST", "/v1/platform/products", Some(&with_live))?.refused(400, WALL_FOUNDED_LATER, "a live wall of the creation that names no key")?;
    let made = Product::created(&server)?;
    let other = Started::of(&server, "other@example.test")?;
    let _signed = server.seal(made.project, &Environment::Live)?;
    let wall: Uuid = server.issued(&Environment::Sandbox)?;
    let body = json!({"developer": other.developer.to_string(), "sandbox": {"wall": wall.to_string()}});
    let joined = server.platform("POST", &format!("/v1/platform/products/{}/members", made.id), Some(&body))?;
    if joined.text("sandbox_wall", "another developer's sandbox wall of the product, a team mate joining at launch")? != wall.to_string() {
        return Err(Failure::unequal("the sandbox wall", &wall, &joined));
    }
    Ok(())
}
