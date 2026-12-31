//! The portal's key reads each wall of a product and signs nothing there (ADR 0005 section 5; founder, 2026-11-26: "supabase way." to "Should
//! Jowgik keep no admin power over developers' walls (b, as recorded), or hold read power like Supabase (a)?"). Which walls those are is
//! what the platform wall states, so a front started again answers the same. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), Failure>`.

mod harness;
mod operations;

use crate::harness::{Founding, Reply, Server, Signing, Stores};
use support::failure::Failure;
use base::id::Uuid;
use engine::command::{Command, Starting};
use contract::founding::Founder;
use contract::state::State;
use contract::wire::Environment;
use serde_json::json;

/// The code of a signature the key's bytes do not give.
const PROOF_DOES_NOT_MATCH: &str = "JG411";

/// The code of a signed claim naming another wall than the one it is proven in.
const CLAIM_OF_ANOTHER_WALL: &str = "JG416";

/// The code of a portal read of a wall holding no platform administration agent.
const READ_UNADMINISTERED: &str = "JG1632";

/// A product's three walls, each founded by the developer's own key.
struct Product {
    project: Founding,
    live: Founding,
    sandbox: Founding,
}

impl Product {
    fn made(server: &Server<'_>) -> Result<Self, Failure> {
        let started = server.platform("POST", "/v1/platform/developer", &json!({"account": "dev@example.test", "organization": "Notes Inc"}))?;
        let (developer, organization) = (started.id("developer", "the developer started")?, started.id("organization", "the developer started")?);
        let made = Self { project: Founding::issued(server, &Environment::Live)?, live: Founding::issued(server, &Environment::Live)?, sandbox: Founding::issued(server, &Environment::Sandbox)? };
        let asked = json!({
            "developer": developer.to_string(),
            "organization": organization.to_string(),
            "name": "Notes",
            "project": made.project.body,
            "live": made.live.body,
            "sandbox": made.sandbox.body,
        });
        let _product = server.platform("POST", "/v1/platform/products", &asked)?.id("product", "the product made")?;
        Ok(made)
    }

    const fn walls(&self) -> [(&'static str, &Founding); 3] {
        [("the project wall", &self.project), ("the live wall", &self.live), ("the sandbox wall", &self.sandbox)]
    }
}

/// The start of a unit of `wall`'s Agent kind that states its state, signed by `signing`: the unit and the reply.
fn started_by(signing: &Signing, server: &Server<'_>, wall: Uuid) -> Result<(Uuid, Reply), Failure> {
    let starting = Starting::of_version(&Founder::agent_kind(wall)?)?.stating(State::Active.stated()?);
    let unit = starting.unit();
    let command = Command::new(signing.signer()?, String::from("starts a unit"), Vec::new())?.starting(starting);
    Ok((unit, signing.act(server, &command)?))
}

/// What `signing` reads of its wall: its kinds, its Agent units and the facts of `unit`, none of them empty.
fn read_by(signing: &Signing, server: &Server<'_>, unit: Uuid, what: &str) -> Result<[Reply; 3], Failure> {
    let kinds = signing.kinds(server)?;
    kinds.lists("kinds", &format!("{what}, its kinds"))?;
    let units = signing.units(server, "Agent")?;
    units.lists("units", &format!("{what}, its agents"))?;
    let facts = signing.facts(server, unit)?;
    facts.lists("facts", &format!("{what}, the facts of a unit"))?;
    Ok([kinds, units, facts])
}

/// The portal reads the project, live and sandbox walls of a product as their developer reads them, and reads the same after the front is
/// started again on the same databases.
#[test]
fn connected_the_portal_reads_each_wall_of_a_product_before_and_after_a_restart() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let (product, before) = {
        let server = Server::start(&stores)?;
        let product = Product::made(&server)?;
        let portal = server.portal()?;
        let mut before = Vec::new();
        for (what, wall) in product.walls() {
            let (unit, acted) = started_by(&wall.first, &server, wall.wall)?;
            let _applied = acted.given(&format!("the developer's act on {what}"))?;
            let own = read_by(&wall.first, &server, unit, &format!("the developer's reads of {what}"))?;
            let read = read_by(&portal.on(wall.wall), &server, unit, &format!("the portal's reads of {what}"))?;
            if read != own {
                return Err(Failure::unequal("the portal's reads, the developer's own", &own, &read).within(what));
            }
            before.push((unit, read));
        }
        (product, before)
    };
    let server = Server::start(&stores)?;
    let portal = server.portal()?;
    for ((what, wall), (unit, before)) in product.walls().into_iter().zip(before) {
        let after = read_by(&portal.on(wall.wall), &server, unit, &format!("the portal's reads of {what} after a restart"))?;
        if after != before {
            return Err(Failure::unequal("the reads of before the restart", &before, &after).within(what));
        }
    }
    Ok(())
}

/// A wall no product of the platform states is not the portal's to read; another secret under the portal's ids reads no product's wall.
#[test]
fn isolated_the_portal_reads_no_wall_outside_a_product_and_a_forger_reads_none() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let product = Product::made(&server)?;
    let portal = server.portal()?;
    let alone = Founding::issued(&server, &Environment::Live)?;
    let (command, key) = (alone.body.get("command"), alone.body.get("key"));
    let _founded = server.platform("POST", &format!("/v1/walls/{}/founding", alone.wall), &json!({"command": command, "key": key}))?.given("a wall founded outside any product")?;
    let _own = alone.first.facts(&server, alone.first.agent())?.given("the wall's own key reads it")?;
    portal.on(alone.wall).facts(&server, alone.first.agent())?.refused(409, READ_UNADMINISTERED, "the portal's read of a wall outside any product")?;
    for (what, wall) in product.walls() {
        portal.forged().on(wall.wall).facts(&server, wall.first.agent())?.refused(403, PROOF_DOES_NOT_MATCH, &format!("a forger's read of {what}"))?;
    }
    Ok(())
}

/// The read power is no power to act: an act the portal's key signs on a product's wall is refused by the wall's own keys.
#[test]
fn enforced_the_portal_signs_no_act_of_a_products_wall() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let product = Product::made(&server)?;
    let portal = server.portal()?;
    for (what, wall) in product.walls() {
        let (_unit, acted) = started_by(&portal.on(wall.wall), &server, wall.wall)?;
        acted.refused(403, CLAIM_OF_ANOTHER_WALL, &format!("the portal's act on {what}"))?;
    }
    Ok(())
}
