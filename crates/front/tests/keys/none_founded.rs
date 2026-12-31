//! A product's founding makes no secret key of its developer and a product has no publishable key (founder, 2026-12-29: "don't
//! provision key unless user provisions it", "Yes. no publishable key."): the answer holds neither, the engine lists none, and each wall
//! holds only the engine's own keys. Beside it the good case: the key the developer orders is shown once and signs on the walls that were
//! founded before it.

use crate::harness::{Developer, Reply, Server, Where};
use crate::product::Product;
use base::id::{self, Uuid};
use contract::founding::Founder;
use contract::state::State;
use contract::wire::Environment;
use engine::command::{Command, Starting};
use serde_json::Value;
use serve::keys::SECRET_PREFIX;
use support::failure::Failure;
use support::project::key_order;

/// The keys each wall is founded with: the product's keeper's and the platform administration agent's (design.md section 8).
const OF_THE_ENGINE: usize = 2;

/// The route of the keys of `made`.
fn route(made: &Product) -> String {
    format!("/v1/platform/products/{}/keys", made.id)
}

/// The ids of the keys the engine lists for `made`.
fn listed(server: &Server, made: &Product) -> Result<Vec<Uuid>, Failure> {
    let reply = server.platform("GET", &route(made), None)?;
    let keys = reply.body.get("keys").and_then(Value::as_array).ok_or_else(|| Failure::missing("keys", &reply))?;
    keys.iter().map(|key| Ok(id::parse(key.get("key").and_then(Value::as_str).ok_or_else(|| Failure::missing("key id", key))?)?)).collect()
}

/// A unit of the project's Agent kind started at `at`, signed by `developer`'s key: the act's reply.
fn started_unit(server: &Server, developer: &Developer, at: &Where, project: Uuid) -> Result<Reply, Failure> {
    let starting = Starting::of_version(&Founder::agent_kind(project)?)?.stating(State::Active.stated()?);
    let command = Command::new(developer.signer(at)?, String::from("starts a unit"), Vec::new())?.starting(starting);
    Developer::act(server, at, &command)
}

/// The founding answers the product and its project wall, with no secret key and no publishable key; the project, sandbox and live walls
/// each hold only the engine's own keys.
#[test]
fn enforced_a_products_founding_makes_no_key_of_its_developer() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let answer = made.created.body.to_string();
    if made.created.text("project_wall", "the product made")? != made.project.to_string() || made.created.body.get("keys").is_some() || made.created.body.get("publishable").is_some() || answer.contains(SECRET_PREFIX) {
        return Err(Failure::unequal("the founding's answer", "the project wall, no secret key and no publishable key", &made.id));
    }
    let walls = [
        ("the project wall", made.project, Environment::Live, OF_THE_ENGINE),
        ("the sandbox wall", made.sandbox(&server)?, Environment::Sandbox, OF_THE_ENGINE),
        ("the live wall", made.live(&server)?, Environment::Live, OF_THE_ENGINE),
    ];
    let keys = listed(&server, &made)?;
    if !keys.is_empty() {
        return Err(Failure::unequal("the keys the engine lists", "none", &keys));
    }
    for (what, wall, environment, want) in walls {
        let begun = server.rows(wall, &environment)?.begun;
        if begun.len() != want {
            return Err(Failure::unequal("the number of keys begun, the engine's own", &want, &begun).within(what));
        }
    }
    Ok(())
}

/// A key of each environment, ordered by the developer after every wall is founded, is the only one of its environment listed, and signs
/// on the project wall and on its environment's wall.
#[test]
fn correct_the_first_keys_are_the_ones_the_developer_orders() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let walls = [("sandbox", made.sandbox(&server)?), ("production", made.live(&server)?)];
    let mut ordered = Vec::new();
    for (environment, wall) in walls {
        let key = server.platform("POST", &route(&made), Some(&key_order(&made.started.developer, environment, "read-write")))?;
        let developer = Developer::of(&server, &key.text("secret", "the key ordered")?)?;
        if developer.wall()?.wall != wall {
            return Err(Failure::unequal("the wall the ordered key signs on", &wall, &developer.wall()?.wall).within(environment));
        }
        let _on_project = started_unit(&server, &developer, &developer.project, made.project)?.applied("an act of the ordered key on the project wall")?;
        let _on_wall = started_unit(&server, &developer, &developer.wall()?, made.project)?.applied("an act of the ordered key on its environment's wall")?;
        ordered.push(developer.key());
    }
    let keys = listed(&server, &made)?;
    if keys == ordered { Ok(()) } else { Err(Failure::unequal("the keys the engine lists", &ordered, &keys)) }
}
