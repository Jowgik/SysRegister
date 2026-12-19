//! A second factor is not required for a live key (ADR 0005 section 2; founder, 2026-11-27: "stripe and polar handle money and yet don't
//! require authenticator. we just provide dn"): the front makes a product's Sandbox and Production keys and founds the live wall with
//! none, and a client-signed live key's beginning applies with none. A factor the portal does send is still proven: one signed for
//! another wall is refused. The harness and the product helpers are the keys tests' own files, included once and not copied.
//! Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

#[path = "../keys/harness.rs"]
mod harness;
#[path = "../keys/product.rs"]
mod product;

use crate::harness::{Developer, Reply, Server, Where, now, shown};
use crate::product::{Product, SECOND_FACTOR, Started, passed_now};
use base::id::{self, Uuid};
use engine::command::Command;
use serve::keys::Secret;
use contract::wire::Environment;
use serde_json::{Value, json};

/// The code of a signature the key's bytes do not give.
const PROOF_DOES_NOT_MATCH: &str = "JG411";

/// How long before now the stale factor was passed, in microseconds: six minutes, past the five a factor once covered.
const SIX_MINUTES: i64 = 360_000_000;

/// The reply must not be a refusal for want of a second factor (JG1515), which no act is refused with any more.
fn not_for_a_factor(reply: &Reply, what: &str) -> Result<(), String> {
    if reply.body.get("code").and_then(Value::as_str) == Some(SECOND_FACTOR) {
        return Err(format!("{what}: want no refusal for a second factor, got {reply:?}"));
    }
    Ok(())
}

/// A product made with no second factor: the creation's reply.
fn created_without_factor(server: &Server) -> Result<Product, String> {
    let started = Started::of(server, "dev@example.test")?;
    let project = server.issued(Environment::Live)?;
    let created = server.platform("POST", "/v1/platform/products", Some(&started.creation(json!({"wall": project.to_string()}), None)))?;
    not_for_a_factor(&created, "a creation with no second factor")?;
    let product = id::parse(&created.text("product", "a product made with no second factor")?).map_err(shown)?;
    Ok(Product { started, product, project, created })
}

/// The product's live wall founded with no second factor.
fn live_without_factor(server: &Server, made: &Product) -> Result<Uuid, String> {
    let _signed = server.seal(made.project, Environment::Live)?;
    let wall = server.issued(Environment::Live)?;
    let founded = server.platform("POST", &format!("/v1/platform/products/{}/live", made.product), Some(&made.live_body(wall, None)))?;
    not_for_a_factor(&founded, "a live wall with no second factor")?;
    if founded.text("live_wall", "a live wall founded with no second factor")? != wall.to_string() {
        return Err(format!("want the live wall {wall} named, got {founded:?}"));
    }
    Ok(wall)
}

/// The command that begins a new key of the developer's origin on the wall `at`, signed by the developer's key, and the new key's id.
fn begins_a_key(developer: &Developer, text: &str, at: Where) -> Result<(Command, Uuid), String> {
    let own = Secret::parse(text).map_err(shown)?;
    if own.key() != developer.key() {
        return Err(format!("want the developer's key {}, got {}", own.key(), developer.key()));
    }
    let seed = contract::secret::drawn().map_err(shown)?;
    let next = Secret::of(seed, at.wall, own.origin(), id::issue());
    let public = next.signing(at.agent).map_err(shown)?.public();
    Ok((Command::new(developer.signer(at)?, String::from("begins a key"), Vec::new()).map_err(shown)?.beginning_key(public), next.key()))
}

/// A product created with no second factor has its Sandbox and Production keys, each with its secret, and its sandbox and live walls
/// are founded with none.
#[test]
fn correct_a_product_with_no_second_factor_has_its_sandbox_and_production_keys() -> Result<(), String> {
    let server = Server::start()?;
    let made = created_without_factor(&server)?;
    let _sandbox_secret = made.secret("sandbox")?;
    let _production_secret = made.secret("production")?;
    let sandbox_wall = made.sandbox(&server)?;
    let _live_wall = live_without_factor(&server, &made)?;
    let sandbox = Developer::of(&server, &made.secret("sandbox")?)?;
    if sandbox.wall()?.wall != sandbox_wall {
        return Err(format!("want the Sandbox key's wall {sandbox_wall}"));
    }
    Ok(())
}

/// A client-signed live key's beginning applies with no second factor, and with one passed six minutes before it; the old rule refused
/// both. The key is a row of the wall afterwards.
#[test]
fn correct_a_live_key_begun_with_no_second_factor_applies() -> Result<(), String> {
    let server = Server::start()?;
    let made = created_without_factor(&server)?;
    let _sandbox_wall = made.sandbox(&server)?;
    let live_wall = live_without_factor(&server, &made)?;
    let text = made.secret("production")?;
    let production = Developer::of(&server, &text)?;
    let (on_live, on_project) = (production.wall()?, production.project.clone());
    if on_live.wall != live_wall {
        return Err(format!("want the Production key's wall {live_wall}, got {}", on_live.wall));
    }
    let (begin, begun) = begins_a_key(&production, &text, on_live.clone())?;
    let _applied = production.act(&server, on_live.clone(), &begin)?.applied("a live key begun with no second factor")?;
    let (project_begin, _project_begun) = begins_a_key(&production, &text, on_project.clone())?;
    let _on_project = production.act(&server, on_project, &project_begin)?.applied("a key begun on the project wall with no second factor")?;
    let stale = server.factor(on_live.wall, now()?.checked_sub(SIX_MINUTES).ok_or_else(|| String::from("the time is before 1970"))?)?;
    let (old_begin, _old_begun) = begins_a_key(&production, &text, on_live.clone())?;
    let _old = production.act_factored(&server, on_live, &old_begin, stale)?.applied("a live key begun with a factor six minutes old")?;
    let _signed = server.seal(live_wall, Environment::Live)?;
    let rows = server.rows(live_wall, Environment::Live)?;
    if !rows.begun.contains(&begun) {
        return Err(format!("want the key {begun} among the keys begun on the live wall"));
    }
    rows.set.named(begun).map_err(shown)?.valid_at(now()?).map_err(|refusal| format!("want the begun key current, got {refusal:?}"))
}

/// A factor the portal signed for another wall is still refused, on a creation and on a client-signed live key's beginning: it is read
/// when it is sent, though none is needed; and its refusal is the proof's, not one for a second factor.
#[test]
fn correct_a_second_factor_signed_for_another_wall_is_still_refused() -> Result<(), String> {
    let server = Server::start()?;
    let started = Started::of(&server, "dev@example.test")?;
    let project = server.issued(Environment::Live)?;
    let other = passed_now(&server, id::issue())?;
    server.platform("POST", "/v1/platform/products", Some(&started.creation(json!({"wall": project.to_string()}), Some(other))))?.refused(403, PROOF_DOES_NOT_MATCH, "a creation with a factor signed for another wall")?;
    let made = created_without_factor(&server)?;
    let _sandbox_wall = made.sandbox(&server)?;
    let _live_wall = live_without_factor(&server, &made)?;
    let text = made.secret("production")?;
    let production = Developer::of(&server, &text)?;
    let at = production.wall()?;
    let (begin, _begun) = begins_a_key(&production, &text, at.clone())?;
    let foreign = passed_now(&server, id::issue())?;
    let refused = production.act_factored(&server, at.clone(), &begin, foreign)?;
    refused.refused(403, PROOF_DOES_NOT_MATCH, "a live key begun with a factor signed for another wall")?;
    let received = production.proof(at.clone(), [0_u8; 32], id::issue())?;
    if received.claim().wall() != at.wall {
        return Err(String::from("want the key's claim to name the live wall"));
    }
    not_for_a_factor(&refused, "a live key begun with a factor signed for another wall")
}

/// A factor the portal sends, passed now for the wall, is read and accepted as before: the creation and the live wall's founding apply.
#[test]
fn correct_a_second_factor_passed_now_is_still_accepted() -> Result<(), String> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let wall = made.live(&server)?;
    let production = Developer::of(&server, &made.secret("production")?)?;
    if production.wall()?.wall != wall {
        return Err(format!("want the Production key's wall {wall}"));
    }
    Ok(())
}
