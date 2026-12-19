//! A second developer joins a product (defect 61; founder, 2026-12-06: "no. team mates are needed on launch."): the engine founds the
//! developer's sandbox wall under the product's project with the product's keeper, makes them a Sandbox key and answers its secret once,
//! and the developer starts a unit on the sandbox with it. The first developer's sandbox is the same act, unchanged, and a developer the
//! platform never started is refused. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

use crate::harness::{Developer, Server, shown};
use crate::product::{Product, Started};
use base::id;
use engine::command::{Command, Starting};
use contract::founding::Founder;
use contract::state::State;
use contract::wire::Environment;
use serde_json::{Value, json};

/// The code of a platform act for a developer the platform never started.
const DEVELOPER_NOT_STARTED: &str = "JG1514";

/// The second developer's join founds their sandbox with the engine's own act, makes them a Sandbox key shown once, and they start a unit
/// on it; the first developer's sandbox is the same act.
#[test]
fn correct_a_second_developer_joins_and_starts_a_unit_on_the_sandbox_the_engine_founded() -> Result<(), String> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let first = made.sandbox(&server)?;
    let second = Started::of(&server, "second@example.test")?;
    let wall = server.issued(Environment::Sandbox)?;
    let body = json!({"developer": second.developer.to_string(), "sandbox": {"wall": wall.to_string()}});
    let joined = server.platform("POST", &format!("/v1/platform/products/{}/members", made.product), Some(&body))?;
    if joined.text("sandbox_wall", "the joined developer's sandbox")? != wall.to_string() {
        return Err(format!("want the sandbox wall {wall}, got {joined:?}"));
    }
    let key = joined.body.get("key").ok_or_else(|| format!("no Sandbox key in {joined:?}"))?;
    let secret = key.get("secret").and_then(Value::as_str).ok_or_else(|| format!("no secret in the Sandbox key {key:?}"))?;
    let developer = Developer::of(&server, secret)?;
    let at = developer.wall()?;
    if at.wall != wall {
        return Err(format!("want the key to sign on the joined sandbox {wall}, got {}", at.wall));
    }
    let starting = Starting::of_version(&Founder::agent_kind(made.project).map_err(shown)?).map_err(shown)?.stating(State::Active.stated().map_err(shown)?);
    let command = Command::new(developer.signer(at.clone())?, String::from("starts a unit on the joined sandbox"), Vec::new()).map_err(shown)?.starting(starting);
    let _unit = developer.act(&server, at, &command)?.applied("a unit started on the joined sandbox")?;
    // The first developer's sandbox answers the same act, unchanged.
    let again = server.platform("POST", &format!("/v1/platform/products/{}/members", made.product), Some(&json!({"developer": made.started.developer.to_string(), "sandbox": {"wall": first.to_string()}})))?;
    if again.text("sandbox_wall", "the first developer's sandbox sent again")? != first.to_string() {
        return Err(format!("want the first developer's sandbox {first} answered again, got {again:?}"));
    }
    Ok(())
}

/// A join by a developer the platform never started is refused with the existing code, and founds no sandbox.
#[test]
fn enforced_a_join_by_a_developer_the_platform_never_started_is_refused() -> Result<(), String> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let wall = server.issued(Environment::Sandbox)?;
    let body = json!({"developer": id::issue().to_string(), "sandbox": {"wall": wall.to_string()}});
    server.platform("POST", &format!("/v1/platform/products/{}/members", made.product), Some(&body))?.refused(403, DEVELOPER_NOT_STARTED, "a join by a developer the platform never started")
}
