//! A product on the platform wall without a wall, and a product started on its own engine under a carried id: keys answered, its walls
//! founded and a key usable, the same id refused before any wall is founded, two at once, and half a body refused at the parser.

use crate::harness::{Developer, Reply, Server, Signed, Stores};
use crate::made::{DEVELOPER, Ids, Listed, PRODUCTS, listed, name_shown, passed_now, secret, started_unit};
use base::id::{self, Uuid};
use contract::wire::Environment;
use serde_json::{Value, json};
use support::failure::Failure;

/// A product's id with no project.
const WITHOUT_PROJECT: &str = "JG1572";

/// A live wall, a sandbox wall or a second factor with no project.
const WALLS_WITHOUT_PROJECT: &str = "JG1573";

/// A product the engine holds under the carried id already.
const PRODUCT_HELD: &str = "JG1575";

/// No product of this id: the platform wall holds no project wall of it.
const PRODUCT_UNKNOWN: &str = "JG1516";

/// A product with no project states its name and organization and founds no wall: the answer names none, the platform lists it with its
/// project wall and live wall unstated, and a developer cannot join it, for it holds no project wall.
#[test]
fn correct_a_product_without_a_project_is_recorded_and_founds_no_wall() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let started = server.platform("POST", DEVELOPER, Some(&json!({"account": "dev@example.test", "organization": "Notes Inc"})))?;
    let (developer, organization) = (started.id("developer", "the developer started")?, started.id("organization", "the developer started")?);
    let recorded = server.platform("POST", PRODUCTS, Some(&json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "Notes"})))?;
    let product = recorded.id("product", "the product recorded")?;
    for field in ["project_wall", "live_wall", "sandbox_wall"] {
        if recorded.body.get(field) != Some(&Value::Null) {
            return Err(Failure::standing("a field of a wall that was not founded", &[&recorded]).within(&field));
        }
    }
    let want = vec![(product, Listed { name: name_shown("Notes")?, project_wall: false, live_wall: false })];
    let got = listed(&server, organization)?;
    if got != want {
        return Err(Failure::unequal("the products listed", &want, &got));
    }
    let sandbox = server.issued(&Environment::Sandbox)?;
    let body = json!({"developer": developer.to_string(), "sandbox": {"wall": sandbox.to_string()}});
    server.platform("POST", &format!("{PRODUCTS}/{product}/members"), Some(&body))?.refused(404, PRODUCT_UNKNOWN, "a developer joining a product that holds no wall")
}

/// On a product's engine a product started under a carried id answers that id, and the developer's two keys are ordered under it; its
/// sandbox and live walls are founded after, and each key signs an act on its wall.
#[test]
fn correct_a_product_under_a_carried_id_answers_its_keys_and_founds_its_walls() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let ids = Ids::issued();
    let _started = ids.start(&server, "dev@example.test", "Notes Inc")?.id("developer", "the developer started")?;
    let (project, created) = ids.found(&server, "Notes")?;
    if created.id("product", "the product founded")? != ids.product || created.id("project_wall", "the product founded")? != project {
        return Err(Failure::unequal("the product and its project", &(ids.product, project), &created));
    }
    let (sandbox_secret, production_secret) = (secret(&server, &ids, "sandbox")?, secret(&server, &ids, "production")?);
    let (sandbox_wall, live_wall) = (ids.sandbox(&server, project)?, ids.live(&server, project)?);
    let sandbox = Developer::of(&server, &sandbox_secret)?;
    let production = Developer::of(&server, &production_secret)?;
    if sandbox.wall()?.wall != sandbox_wall || production.wall()?.wall != live_wall {
        return Err(Failure::missing("wall of its environment in each key's place", &(sandbox_wall, live_wall)));
    }
    for (what, developer) in [("the Sandbox key", &sandbox), ("the Production key", &production)] {
        let _on_project = started_unit(&server, developer, &developer.project, project)?.applied(&format!("{what} on the project wall"))?;
        let _on_wall = started_unit(&server, developer, &developer.wall()?, project)?.applied(&format!("{what} on its environment's wall"))?;
    }
    let want = vec![(ids.product, Listed { name: name_shown("Notes")?, project_wall: true, live_wall: true })];
    let got = listed(&server, ids.organization)?;
    if got == want {
        Ok(())
    } else {
        Err(Failure::unequal("the products listed", &want, &got))
    }
}

/// A product the engine holds under the carried id is refused JG1575 before any wall is founded: the project wall the second request
/// named is still issued and unfounded, so another product's creation takes it, and the engine holds one product of the id.
#[test]
fn enforced_a_product_id_the_engine_holds_is_refused_before_any_wall_is_founded() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.platform_wall()?;
    let ids = Ids::issued();
    let _started = ids.start(&server, "dev@example.test", "Notes Inc")?.id("developer", "the developer started")?;
    let (_project, created) = ids.found(&server, "Notes")?;
    let _product = created.id("product", "the product founded")?;
    let second = server.issued(&Environment::Live)?;
    let body = ids.product_body("Notes", second, &passed_now(&server, second)?);
    server.platform("POST", PRODUCTS, Some(&body))?.refused(409, PRODUCT_HELD, "the same product id again")?;
    // The wall was not founded: the front still holds it issued, and another product is founded on it.
    let other = Ids { product: id::issue(), ..ids };
    let taken = other.product_body("Other", second, &passed_now(&server, second)?);
    let made = server.platform("POST", PRODUCTS, Some(&taken))?;
    if made.id("project_wall", "another product on the wall the refusal left unfounded")? != second {
        return Err(Failure::unequal("the project of the product", &second, &made));
    }
    let held = stores.units(wall, "Product")?;
    let mut want = vec![ids.product, other.product];
    want.sort();
    if held == want {
        Ok(())
    } else {
        Err(Failure::unequal("the products held", &want, &held))
    }
}

/// Two requests for the same product id at once start one product: one is answered, the other refused JG1575.
#[test]
fn concurrent_requests_for_the_same_product_id_start_one_product() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.platform_wall()?;
    let ids = Ids::issued();
    let _started = ids.start(&server, "dev@example.test", "Notes Inc")?.id("developer", "the developer started")?;
    let mut requests: Vec<Signed> = Vec::new();
    for _each in 0_u8..2_u8 {
        let project: Uuid = server.issued(&Environment::Live)?;
        requests.push(server.signed("POST", PRODUCTS, Some(&ids.product_body("Notes", project, &passed_now(&server, project)?)))?);
    }
    let replies: Vec<Reply> = std::thread::scope(|scope| {
        let handles: Vec<_> = requests.iter().map(|request| scope.spawn(|| request.send())).collect();
        handles.into_iter().map(|handle| handle.join().map_err(|panicked| Failure::missing("end of a request's thread", &panicked)).and_then(|reply| reply)).collect::<Result<Vec<Reply>, Failure>>()
    })?;
    let answered = replies.iter().filter(|reply| reply.status == 200).count();
    let refused = replies.iter().filter(|reply| reply.status == 409 && reply.body.get("code").and_then(Value::as_str) == Some(PRODUCT_HELD)).count();
    if answered != 1 || refused != 1 {
        return Err(Failure::unequal("one answered and one refused", PRODUCT_HELD, &replies));
    }
    let held = stores.units(wall, "Product")?;
    if held == vec![ids.product] {
        Ok(())
    } else {
        Err(Failure::unequal("the one product held", &ids.product, &held))
    }
}

/// Half a product body is refused at the parser and starts nothing: a product id with no project (JG1572), and a live wall, a sandbox
/// wall or a second factor with no project (JG1573).
#[test]
fn enforced_half_a_product_body_is_refused_at_the_parser() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.platform_wall()?;
    let ids = Ids::issued();
    let _started = ids.start(&server, "dev@example.test", "Notes Inc")?.id("developer", "the developer started")?;
    let wall_body = || json!({"wall": id::issue().to_string()});
    let with = |field: &str, value: Value| {
        json!({"developer": ids.developer.to_string(), "organization": ids.organization.to_string(), "name": "Notes", field: value})
    };
    let factor = passed_now(&server, id::issue())?;
    let cases: [(&str, Value, &str); 4] = [
        ("a product id and no project", with("product", json!(ids.product.to_string())), WITHOUT_PROJECT),
        ("a live wall and no project", with("live", wall_body()), WALLS_WITHOUT_PROJECT),
        ("a sandbox wall and no project", with("sandbox", wall_body()), WALLS_WITHOUT_PROJECT),
        ("a second factor and no project", with("second_factor", factor), WALLS_WITHOUT_PROJECT),
    ];
    for (what, body, code) in cases {
        server.platform("POST", PRODUCTS, Some(&body))?.refused(400, code, what)?;
    }
    let held = stores.units(wall, "Product")?;
    if held.is_empty() {
        Ok(())
    } else {
        Err(Failure::standing("a product of a refused body", &held))
    }
}
