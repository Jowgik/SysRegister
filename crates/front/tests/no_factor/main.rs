//! A second factor is not required for a live key (ADR 0005 section 2; founder, 2026-11-27: "stripe and polar handle money and yet don't
//! require authenticator. we just provide dn"): the front makes a product's Sandbox and Production keys and founds the live wall with
//! none, and a client-signed live key's beginning applies with none. A factor the portal does send is still proven: one signed for
//! another wall is refused. The harness and the product helpers are the keys tests' own files, included once and not copied.
//! Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

#[path = "../keys/harness.rs"]
mod harness;
#[path = "../keys/product.rs"]
mod product;

use crate::harness::{Developer, Reply, Server, Where, now};
use crate::product::{Product, SECOND_FACTOR, Started, ordered, passed_now};
use base::id::{self, Uuid};
use engine::command::Command;
use serve::keys::Secret;
use contract::wire::Environment;
use serde_json::{Value, json};
use support::failure::Failure;

/// The code of a signature the key's bytes do not give.
const PROOF_DOES_NOT_MATCH: &str = "JG411";

/// How long before now the stale factor was passed, in microseconds: six minutes, past the five a factor once covered.
const SIX_MINUTES: i64 = 360_000_000;

/// The reply must not be a refusal for want of a second factor (JG1515), which no act is refused with any more.
fn not_for_a_factor(reply: &Reply, what: &str) -> Result<(), Failure> {
    if reply.body.get("code").and_then(Value::as_str) == Some(SECOND_FACTOR) {
        return Err(Failure::unequal("a refusal for a second factor", "none", reply).within(what));
    }
    Ok(())
}

/// A product made with no second factor, with the developer's two keys ordered with none: the creation's reply and the orders'.
fn created_without_factor(server: &Server) -> Result<Product, Failure> {
    let started = Started::of(server, "dev@example.test")?;
    let project = server.issued(&Environment::Live)?;
    let created = server.platform("POST", "/v1/platform/products", Some(&started.creation(&json!({"wall": project.to_string()}), None)))?;
    not_for_a_factor(&created, "a creation with no second factor")?;
    let product = id::parse(&created.text("product", "a product made with no second factor")?)?;
    let ordered = ordered(server, product, started.developer, &["sandbox", "production"], "admin")?;
    Ok(Product { started, id: product, project, created, ordered })
}

/// The product's live wall founded with no second factor.
fn live_without_factor(server: &Server, made: &Product) -> Result<Uuid, Failure> {
    let _signed = server.seal(made.project, &Environment::Live)?;
    let wall = server.issued(&Environment::Live)?;
    let founded = server.platform("POST", &format!("/v1/platform/products/{}/live", made.id), Some(&made.live_body(wall, None)))?;
    not_for_a_factor(&founded, "a live wall with no second factor")?;
    if founded.text("live_wall", "a live wall founded with no second factor")? != wall.to_string() {
        return Err(Failure::unequal("the live wall named", &wall, &founded));
    }
    Ok(wall)
}

/// The command that begins a new key of the developer's origin on the wall `at`, signed by the developer's key, and the new key's id.
fn begins_a_key(developer: &Developer, text: &str, at: &Where) -> Result<(Command, Uuid), Failure> {
    let own = Secret::parse(text)?;
    if own.key() != developer.key() {
        return Err(Failure::unequal("the developer's key", &own.key(), &developer.key()));
    }
    let seed = contract::secret::drawn()?;
    let next = Secret::of(seed, at.wall, own.origin(), id::issue());
    let public = next.signing(at.agent)?.public();
    Ok((Command::new(developer.signer(at)?, String::from("begins a key"), Vec::new())?.beginning_key(public), next.key()))
}

/// A product created with no second factor has its Sandbox and Production keys, each with its secret, and its sandbox and live walls
/// are founded with none.
#[test]
fn correct_a_product_with_no_second_factor_has_its_sandbox_and_production_keys() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = created_without_factor(&server)?;
    if made.created.body.get("publishable").is_some() {
        return Err(Failure::unequal("publishable keys of a creation with no second factor", "none", &made.id));
    }
    let _sandbox_secret = made.secret("sandbox")?;
    let _production_secret = made.secret("production")?;
    let sandbox_wall = made.sandbox(&server)?;
    let _live_wall = live_without_factor(&server, &made)?;
    let sandbox = Developer::of(&server, &made.secret("sandbox")?)?;
    if sandbox.wall()?.wall != sandbox_wall {
        return Err(Failure::missing("the Sandbox key's wall", &sandbox_wall));
    }
    Ok(())
}

/// A client-signed live key's beginning applies with no second factor, and with one passed six minutes before it; the old rule refused
/// both. The key is a row of the wall afterwards.
#[test]
fn correct_a_live_key_begun_with_no_second_factor_applies() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = created_without_factor(&server)?;
    let _sandbox_wall = made.sandbox(&server)?;
    let live_wall = live_without_factor(&server, &made)?;
    let text = made.secret("production")?;
    let production = Developer::of(&server, &text)?;
    let (on_live, on_project) = (production.wall()?, production.project.clone());
    if on_live.wall != live_wall {
        return Err(Failure::unequal("the Production key's wall", &live_wall, &on_live.wall));
    }
    let (command, begun) = begins_a_key(&production, &text, &on_live)?;
    let _applied = Developer::act(&server, &on_live, &command)?.applied("a live key begun with no second factor")?;
    let (project_begin, _project_begun) = begins_a_key(&production, &text, &on_project)?;
    let _on_project = Developer::act(&server, &on_project, &project_begin)?.applied("a key begun on the project wall with no second factor")?;
    let stale = server.factor(on_live.wall, now()?.checked_sub(SIX_MINUTES).ok_or_else(|| Failure::overflow("a time six minutes before now"))?)?;
    let (old_begin, _old_begun) = begins_a_key(&production, &text, &on_live)?;
    let _old = Developer::act_factored(&server, &on_live, &old_begin, &stale)?.applied("a live key begun with a factor six minutes old")?;
    let _signed = server.seal(live_wall, &Environment::Live)?;
    let rows = server.rows(live_wall, &Environment::Live)?;
    if !rows.begun.contains(&begun) {
        return Err(Failure::missing("key among the keys begun on the live wall", &begun));
    }
    rows.set.named(begun)?.valid_at(now()?).map_err(|refusal| Failure::from(refusal).within("the begun key current"))
}

/// A factor the portal signed for another wall is still refused, on a creation and on a client-signed live key's beginning: it is read
/// when it is sent, though none is needed; and its refusal is the proof's, not one for a second factor.
#[test]
fn correct_a_second_factor_signed_for_another_wall_is_still_refused() -> Result<(), Failure> {
    let server = Server::start()?;
    let started = Started::of(&server, "dev@example.test")?;
    let project = server.issued(&Environment::Live)?;
    let other = passed_now(&server, id::issue())?;
    server.platform("POST", "/v1/platform/products", Some(&started.creation(&json!({"wall": project.to_string()}), Some(other))))?.refused(403, PROOF_DOES_NOT_MATCH, "a creation with a factor signed for another wall")?;
    let made = created_without_factor(&server)?;
    let _sandbox_wall = made.sandbox(&server)?;
    let _live_wall = live_without_factor(&server, &made)?;
    let text = made.secret("production")?;
    let production = Developer::of(&server, &text)?;
    let at = production.wall()?;
    let (begin, _begun) = begins_a_key(&production, &text, &at)?;
    let foreign = passed_now(&server, id::issue())?;
    let refused = Developer::act_factored(&server, &at, &begin, &foreign)?;
    refused.refused(403, PROOF_DOES_NOT_MATCH, "a live key begun with a factor signed for another wall")?;
    let received = production.proof(&at, [0_u8; 32], id::issue())?;
    if received.claim().wall() != at.wall {
        return Err(Failure::unequal("the live wall in the key's claim", &at.wall, &received.claim().wall()));
    }
    not_for_a_factor(&refused, "a live key begun with a factor signed for another wall")
}

/// A factor the portal sends, passed now for the wall, is read and accepted as before: the creation and the live wall's founding apply.
#[test]
fn correct_a_second_factor_passed_now_is_still_accepted() -> Result<(), Failure> {
    let server = Server::start()?;
    let mut made = Product::created(&server)?;
    made.ordered = ordered(&server, made.id, made.started.developer, &["sandbox", "production"], "read-write")?;
    let wall = made.live(&server)?;
    let production = Developer::of(&server, &made.secret("production")?)?;
    if production.wall()?.wall != wall {
        return Err(Failure::missing("the Production key's wall", &wall));
    }
    Ok(())
}
