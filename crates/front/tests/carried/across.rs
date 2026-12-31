//! The whole path across two fronts on two sets of databases: the platform front issues the developer's, the organization's and the
//! product's ids and records the product without a wall; the product front starts the same three under those ids, founds the product's
//! walls and answers its keys. Then the product front is restarted on its databases and still holds them.

use crate::harness::{Developer, Server, Stores};
use crate::made::{DEVELOPER, Ids, Listed, PRODUCTS, listed, name_shown, secret, started_unit};
use base::id::Uuid;
use serde_json::json;
use support::failure::Failure;

/// A product the engine holds under the carried id already.
const PRODUCT_HELD: &str = "JG1575";

/// The ids the platform front issued for one developer, their organization and one product, and the keys the product front answered.
struct Across {
    ids: Ids,
    project: Uuid,
    sandbox: String,
    production: String,
    membership: Uuid,
}

/// The three ids issued on the platform front's wall, and the product recorded there without a wall.
fn issued_on_the_platform(platform: &Server<'_>) -> Result<Ids, Failure> {
    let started = platform.platform("POST", DEVELOPER, Some(&json!({"account": "dev@example.test", "organization": "Notes Inc"})))?;
    let (developer, organization) = (started.id("developer", "the developer started on the platform front")?, started.id("organization", "the developer started on the platform front")?);
    let recorded = platform.platform("POST", PRODUCTS, Some(&json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "Notes"})))?;
    Ok(Ids { developer, organization, product: recorded.id("product", "the product recorded on the platform front")? })
}

/// The platform wall of `stores` holds the developer, the organization and the product of `ids`, each under its id and no other.
fn holds_the_three(stores: &Stores, wall: Uuid, ids: &Ids, what: &str) -> Result<(), Failure> {
    let (developers, organizations, products) = (stores.units(wall, "Developer")?, stores.units(wall, "Organization")?, stores.units(wall, "Product")?);
    if developers == [ids.developer] && organizations == [ids.organization] && products == [ids.product] {
        Ok(())
    } else {
        Err(Failure::unequal("the developers, the organizations and the products", ids, &(developers, organizations, products)).within(what))
    }
}

/// The platform front's list for the organization states the product without its walls; the product front's states both.
fn listed_as(server: &Server<'_>, ids: &Ids, project_wall: bool, live_wall: bool, what: &str) -> Result<(), Failure> {
    let want = vec![(ids.product, Listed { name: name_shown("Notes")?, project_wall, live_wall })];
    let got = listed(server, ids.organization)?;
    if got == want {
        Ok(())
    } else {
        Err(Failure::unequal("the products listed", &want, &got).within(what))
    }
}

/// The path from the platform front to the product front, up to the walls founded and a key's act applied.
fn across(platform: &Server<'_>, product: &Server<'_>) -> Result<Across, Failure> {
    let ids = issued_on_the_platform(platform)?;
    let started = ids.start(product, "dev@example.test", "Notes Inc")?;
    if (started.id("developer", "the carried start")?, started.id("organization", "the carried start")?) != (ids.developer, ids.organization) {
        return Err(Failure::unequal("the ids the product front starts", &ids, &started));
    }
    let membership = started.id("membership", "the carried start")?;
    let (project, created) = ids.found(product, "Notes")?;
    if created.id("product", "the product founded on the product front")? != ids.product {
        return Err(Failure::unequal("the product the product front founds", &ids.product, &created));
    }
    let (sandbox, production) = (secret(product, &ids, "sandbox")?, secret(product, &ids, "production")?);
    let (sandbox_wall, live_wall) = (ids.sandbox(product, project)?, ids.live(product, project)?);
    let (sandbox_key, production_key) = (Developer::of(product, &sandbox)?, Developer::of(product, &production)?);
    if sandbox_key.wall()?.wall != sandbox_wall || production_key.wall()?.wall != live_wall {
        return Err(Failure::missing("wall in each key's place", &(sandbox_wall, live_wall)));
    }
    let _applied = started_unit(product, &production_key, &production_key.wall()?, project)?.applied("the Production key on the live wall")?;
    Ok(Across { ids, project, sandbox, production, membership })
}

/// The same three ids stand on both fronts: the platform front's wall and the product front's wall each hold the developer, the
/// organization and the product under the ids the platform front issued, and the platform front lists the product with no walls where
/// the product front lists it with both.
#[test]
fn correct_the_same_three_ids_stand_on_two_fronts_on_two_database_sets() -> Result<(), Failure> {
    let (platform_stores, product_stores) = (Stores::create()?, Stores::create()?);
    let (platform, product) = (Server::start(&platform_stores)?, Server::start(&product_stores)?);
    let (platform_wall, product_wall) = (platform.platform_wall()?, product.platform_wall()?);
    if platform_wall == product_wall {
        return Err(Failure::missing("second platform wall", &platform_wall));
    }
    let made = across(&platform, &product)?;
    holds_the_three(&platform_stores, platform_wall, &made.ids, "the platform front")?;
    holds_the_three(&product_stores, product_wall, &made.ids, "the product front")?;
    listed_as(&platform, &made.ids, false, false, "the platform front's list")?;
    listed_as(&product, &made.ids, true, true, "the product front's list")
}

/// A product front restarted on its databases still holds the three ids and the keys: the same ids sent again answer the same, the product
/// id is refused as held, and a key made before the restart still places and acts.
#[test]
fn correct_a_restarted_product_front_still_holds_the_three_ids() -> Result<(), Failure> {
    let (platform_stores, product_stores) = (Stores::create()?, Stores::create()?);
    let platform = Server::start(&platform_stores)?;
    let mut product = Server::start(&product_stores)?;
    let product_wall = product.platform_wall()?;
    let made = across(&platform, &product)?;
    product.kill()?;
    drop(product);
    let restarted = Server::start(&product_stores)?;
    if restarted.platform_wall()? != product_wall {
        return Err(Failure::unequal("the platform wall of the restarted front", "the one it held", "another"));
    }
    holds_the_three(&product_stores, product_wall, &made.ids, "the restarted product front")?;
    listed_as(&restarted, &made.ids, true, true, "the restarted product front's list")?;
    let again = made.ids.start(&restarted, "dev@example.test", "Notes Inc")?;
    if again.id("membership", "the carried start sent again")? != made.membership {
        return Err(Failure::unequal("the membership, answered again", &made.membership, &again));
    }
    let second = restarted.issued(&contract::wire::Environment::Live)?;
    let body = made.ids.product_body("Notes", second, &crate::made::passed_now(&restarted, second)?);
    restarted.platform("POST", PRODUCTS, Some(&body))?.refused(409, PRODUCT_HELD, "the product id sent to the restarted front")?;
    let key = Developer::of(&restarted, &made.production)?;
    let _applied = started_unit(&restarted, &key, &key.wall()?, made.project)?.applied("the Production key after the restart")?;
    let sandbox = Developer::of(&restarted, &made.sandbox)?;
    let _on_project = started_unit(&restarted, &sandbox, &sandbox.project, made.project)?.applied("the Sandbox key on the project after the restart")?;
    Ok(())
}
