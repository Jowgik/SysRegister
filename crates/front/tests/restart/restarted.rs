//! A front stopped and started again on the same databases: the platform wall is the one it was, the developer and the product list
//! survive, and a developer's key used by a client that never asked before gets its place, acts, and founds the product's later walls.

use crate::customer::Customer;
use crate::harness::{Developer, Reply, Server, Stores, Where, shown};
use crate::product::Product;
use base::id::Uuid;
use engine::command::{Command, Starting};
use contract::founding::Founder;
use contract::state::State;
use serde_json::Value;

/// A unit of the project's Agent kind started at `at`, signed by `developer`'s key: the act's reply. Every wall of a product carries the
/// project's Agent kind, so the one start serves the project wall and the walls under it.
fn started_unit(server: &Server<'_>, developer: &Developer, at: Where, project: Uuid) -> Result<Reply, String> {
    let starting = Starting::of_version(&Founder::agent_kind(project).map_err(shown)?).map_err(shown)?.stating(State::Active.stated().map_err(shown)?);
    let command = Command::new(developer.signer(at.clone())?, String::from("starts a unit"), Vec::new()).map_err(shown)?.starting(starting);
    developer.act(server, at, &command)
}

/// The names of the products the platform lists for `organization`.
fn listed(server: &Server<'_>, organization: Uuid) -> Result<Vec<Uuid>, String> {
    let reply = server.platform("GET", &format!("/v1/platform/products?organization={organization}"), None)?;
    let products = reply.body.get("products").and_then(Value::as_array).ok_or_else(|| format!("no products in {reply:?}"))?;
    let mut ids = Vec::new();
    for product in products {
        let text = product.get("product").and_then(Value::as_str).ok_or_else(|| format!("no product in {product}"))?;
        ids.push(base::id::parse(text).map_err(shown)?);
    }
    ids.sort_unstable();
    Ok(ids)
}

/// A customer's live wall that states a fact of the attribute the platform wall states its operator's secret by does not pose as the
/// platform: after a restart the platform wall, the key's place and the product list are what they were.
#[test]
fn isolated_a_customers_wall_with_the_platforms_marker_is_not_the_platform() -> Result<(), String> {
    let stores = Stores::create()?;
    let (made, first_wall, secret) = {
        let server = Server::start(&stores)?;
        let made = Product::created(&server)?;
        let secret = made.secret("sandbox")?;
        Customer::founded(&server, serve::platform::OPERATOR_SECRET)?.states(&server, serve::platform::OPERATOR_SECRET)?;
        (made, server.platform_wall()?, secret)
    };
    let server = Server::start(&stores)?;
    let second_wall = server.platform_wall()?;
    if second_wall != first_wall {
        return Err(format!("want the platform wall ({first_wall}) after the customer's wall stated its marker, got {second_wall}"));
    }
    let developer = Developer::of(&server, &secret)?;
    if developer.project.wall != made.project {
        return Err(format!("want the key's place to name the project {}, got {}", made.project, developer.project.wall));
    }
    let got = listed(&server, made.started.organization)?;
    if got == vec![made.product] { Ok(()) } else { Err(format!("want the organization's products {:?}, got {got:?}", vec![made.product])) }
}

/// When the platform wall cannot be opened, a customer's wall that states the platform's marker is not taken for it: the front does not
/// start, so it founds no other platform and serves no customer under one it did not read.
#[test]
fn isolated_a_customers_wall_is_not_taken_for_a_platform_that_cannot_be_opened() -> Result<(), String> {
    let stores = Stores::create()?;
    {
        let server = Server::start(&stores)?;
        let _made = Product::created(&server)?;
        Customer::founded(&server, serve::platform::OPERATOR_SECRET)?.states(&server, serve::platform::OPERATOR_SECRET)?;
        stores.destroy_key(server.platform_wall()?)?;
    }
    match Server::start(&stores) {
        Err(_did_not_listen) => Ok(()),
        Ok(server) => Err(format!("want no start while the platform wall cannot be opened, but a front listened and shows the platform wall {:?}", server.platform_wall())),
    }
}

/// The key alone: after a restart the same key, used by a new client, gets the place it had, whatever came of the platform wall.
#[test]
fn connected_a_key_gets_its_place_from_a_front_started_again() -> Result<(), String> {
    let stores = Stores::create()?;
    let (made, secret) = {
        let server = Server::start(&stores)?;
        let made = Product::created(&server)?;
        let secret = made.secret("sandbox")?;
        (made, secret)
    };
    let server = Server::start(&stores)?;
    let developer = Developer::of(&server, &secret)?;
    if developer.project.wall == made.project { Ok(()) } else { Err(format!("want the key's place to name the project {}, got {}", made.project, developer.project.wall)) }
}

/// After a restart the same key, used by a new client, gets its place and acts; the platform wall is the one it was; the developer and
/// the product list survive; the product's sandbox and live walls are founded with the keys it holds.
#[test]
fn connected_a_restarted_front_keeps_the_platform_the_keys_and_the_product() -> Result<(), String> {
    let stores = Stores::create()?;
    let (made, first_wall, sandbox_secret, production_secret) = {
        let server = Server::start(&stores)?;
        let made = Product::created(&server)?;
        let (sandbox_secret, production_secret) = (made.secret("sandbox")?, made.secret("production")?);
        let sandbox = Developer::of(&server, &sandbox_secret)?;
        let _acted = started_unit(&server, &sandbox, sandbox.project.clone(), made.project)?.applied("before the restart, the Sandbox key on the project wall")?;
        (made, server.platform_wall()?, sandbox_secret, production_secret)
    };
    let server = Server::start(&stores)?;
    let second_wall = server.platform_wall()?;
    if second_wall != first_wall {
        return Err(format!("want the platform wall reopened ({first_wall}), got another ({second_wall})"));
    }
    let sandbox = Developer::of(&server, &sandbox_secret)?;
    let production = Developer::of(&server, &production_secret)?;
    if sandbox.project.wall != made.project || production.project.wall != made.project {
        return Err(format!("want each key's place to name the project {}", made.project));
    }
    for (what, developer) in [("the Sandbox key", &sandbox), ("the Production key", &production)] {
        let _acted = started_unit(&server, developer, developer.project.clone(), made.project)?.applied(&format!("after the restart, {what} on the project wall"))?;
    }
    let (sandbox_wall, live_wall) = (made.sandbox(&server)?, made.live(&server)?);
    let (sandbox, production) = (Developer::of(&server, &sandbox_secret)?, Developer::of(&server, &production_secret)?);
    if sandbox.wall()?.wall != sandbox_wall || production.wall()?.wall != live_wall {
        return Err(format!("want each key's place to name its environment's wall: sandbox {sandbox_wall}, live {live_wall}"));
    }
    for (what, developer) in [("the Sandbox key", &sandbox), ("the Production key", &production)] {
        let _acted = started_unit(&server, developer, developer.wall()?, made.project)?.applied(&format!("{what} on the wall founded after the restart"))?;
    }
    let again = Product::made(&server, crate::product::Started { developer: made.started.developer, organization: made.started.organization }, "Second")?;
    let mut want = vec![made.product, again.product];
    want.sort_unstable();
    let got = listed(&server, made.started.organization)?;
    if got == want { Ok(()) } else { Err(format!("want the organization's products {want:?}, got {got:?}")) }
}
