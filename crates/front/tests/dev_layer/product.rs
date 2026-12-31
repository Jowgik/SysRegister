//! A product made through `POST /v1/platform/products`: its project wall is founded by the request, and its live and sandbox walls are
//! founded under the project once the project's Agent kind is sealed (design.md 4.7), so a deploy moves each of them by its own act.

use crate::harness::{Deployer, Reply, Server, KeyedWall};
use support::failure::Failure;
use base::id::{self, Uuid};
use serve::deploy::Target;
use contract::wire::Environment;
use serde_json::{Value, json};

/// The engine's code of the refusal of a live wall a product holds already.
const LIVE_HELD: &str = "JG1536";

/// The definitions file of one entity kind, a note with a status and a title.
pub(crate) fn notes() -> String {
    let text = |only: &Value| json!({"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": only});
    json!({"kinds": [{
        "name": "Note",
        "atom": "entity",
        "access": "open",
        "state": "status",
        "first": "draft",
        "steps": [{"from": "draft", "to": "published"}, {"from": "published", "to": "draft"}],
        "facts": [
            {"name": "status", "sensitive": false, "required": true, "limits": text(&json!({"only": ["draft", "published"]}))},
            {"name": "title", "sensitive": false, "required": true, "limits": text(&json!("any"))},
        ],
    }]})
    .to_string()
}

/// A developer, their organization and a product whose project wall the request founded: the platform's answers.
pub(crate) struct Made {
    pub(crate) developer: Uuid,
    pub(crate) product: Uuid,
    pub(crate) project: KeyedWall,
}

impl Made {
    /// A developer started and a product made with its project wall only.
    pub(crate) fn started(server: &Server) -> Result<Self, Failure> {
        let started = server.platform("POST", "/v1/platform/developer", Some(&json!({"account": "dev@example.test", "organization": "Notes Inc"})))?;
        let developer = id::parse(&started.text("developer", "the developer started")?)?;
        let organization = id::parse(&started.text("organization", "the developer started")?)?;
        let wall = server.issued(&Environment::Live)?;
        let founding = KeyedWall::own(wall)?;
        let body = json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "Notes", "project": founding.body});
        let made = server.platform("POST", "/v1/platform/products", Some(&body))?;
        let product = id::parse(&made.text("product", "the product made")?)?;
        if made.body.get("project_wall").and_then(Value::as_str) != Some(wall.to_string().as_str()) || !made.body.get("live_wall").is_some_and(Value::is_null) || !made.body.get("sandbox_wall").is_some_and(Value::is_null) {
            return Err(Failure::unequal("the project wall alone in the product's answer", &wall, &made));
        }
        Ok(Self { developer, product, project: founding.wall })
    }

    /// The live wall founded under the project and stated on the product: the wall's key.
    pub(crate) fn live(&self, server: &Server) -> Result<KeyedWall,Failure> {
        let declaring = KeyedWall::declaring(server, &self.project)?;
        let founding = KeyedWall::under(server.issued(&Environment::Live)?, &self.project, &declaring)?;
        let body = json!({"developer": self.developer.to_string(), "live": founding.body});
        let stated = server.platform("POST", &format!("/v1/platform/products/{}/live", self.product), Some(&body))?;
        if stated.text("live_wall", "the live wall founded")? != founding.wall.wall.to_string() {
            return Err(Failure::unequal("the live wall named", &founding.wall.wall, &stated));
        }
        Ok(founding.wall)
    }

    /// The developer's sandbox wall founded under the project and started as the developer's sandbox of the product: the wall's key.
    pub(crate) fn sandbox(&self, server: &Server) -> Result<KeyedWall,Failure> {
        let declaring = KeyedWall::declaring(server, &self.project)?;
        let founding = KeyedWall::under(server.issued(&Environment::Sandbox)?, &self.project, &declaring)?;
        let body = json!({"developer": self.developer.to_string(), "sandbox": founding.body});
        let joined = server.platform("POST", &format!("/v1/platform/products/{}/members", self.product), Some(&body))?;
        if joined.text("sandbox_wall", "the sandbox wall founded")? != founding.wall.wall.to_string() {
            return Err(Failure::unequal("the sandbox wall named", &founding.wall.wall, &joined));
        }
        Ok(founding.wall)
    }
}

/// The versions of the file's kinds a wall holds as the kinds route shows them, by the kind's name: the Agent kind every wall's founding
/// declares for itself is not the file's.
pub(crate) fn versions(wall: &KeyedWall, server: &Server) -> Result<Vec<(String, i64)>, Failure> {
    let kinds = wall.kinds(server)?;
    let listed = kinds.body.get("kinds").and_then(Value::as_array).ok_or_else(|| Failure::missing("kinds", &kinds))?;
    let mut held = Vec::new();
    for kind in listed {
        let name = kind.get("name").and_then(Value::as_str).ok_or_else(|| Failure::missing("name", kind))?;
        let version = kind.get("version").and_then(Value::as_i64).ok_or_else(|| Failure::missing("version", kind))?;
        if name != "Agent" {
            held.push((String::from(name), version));
        }
    }
    Ok(held)
}

/// A deploy run to its end that finished with every act applied and nothing refused: how many acts it applied.
fn finished(server: &Server, project: &KeyedWall, wall: &KeyedWall, target: Target, text: &str) -> Result<usize, Failure> {
    let answers = Deployer { server, project, wall, target }.run(text)?;
    let last = answers.last().ok_or_else(|| Failure::missing("last answer of the deploy", &answers))?;
    if !last.done() || last.refused().is_some() || !last.next().is_empty() {
        return Err(Failure::missing("end of the deploy", &answers));
    }
    Ok(answers.iter().map(|answer| answer.applied().len()).sum())
}

/// A product made by the platform founds its sandbox and live walls under its project: a deploy moves the sandbox wall to the file's
/// kind, then the live wall, each by its own act, and the project holds the one declaration of the kind.
#[test]
fn correct_a_products_sandbox_and_live_walls_founded_under_its_project_take_the_deploy() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Made::started(&server)?;
    let sandbox = made.sandbox(&server)?;
    let live = made.live(&server)?;
    // The project's facts, its kind and the sandbox wall's facts, then the wall's move.
    let first = finished(&server, &made.project, &sandbox, Target::Sandbox, &notes())?;
    if first != 4 {
        return Err(Failure::unequal("the acts applied for the sandbox", &4, &first));
    }
    // The project already holds the facts and the kind: the live wall's facts, then its move.
    let second = finished(&server, &made.project, &live, Target::Production, &notes())?;
    if second != 2 {
        return Err(Failure::unequal("the acts applied for the live wall", &2, &second));
    }
    let want = vec![(String::from("Note"), 1)];
    for (wall, what) in [(&made.project, "the project"), (&sandbox, "the sandbox wall"), (&live, "the live wall")] {
        let held = versions(wall, &server)?;
        if held != want {
            return Err(Failure::unequal("the kinds held", &want, &held).within(what));
        }
    }
    Ok(())
}

/// A product holds one live wall: a second founding is refused JG1536 and founds nothing, so the issued wall stays unfounded.
#[test]
fn correct_a_second_live_wall_is_refused_and_founds_nothing() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Made::started(&server)?;
    let _live = made.live(&server)?;
    let declaring = KeyedWall::declaring(&server, &made.project)?;
    let issued = server.issued(&Environment::Live)?;
    let founding = KeyedWall::under(issued, &made.project, &declaring)?;
    let body = json!({"developer": made.developer.to_string(), "live": founding.body});
    server.platform("POST", &format!("/v1/platform/products/{}/live", made.product), Some(&body))?.refused(409, LIVE_HELD, "a second live wall")?;
    let proof = founding.wall.proof_json(contract::wire::Asked::Kinds.hash(issued)?)?;
    server.send("GET", &format!("/v1/walls/{issued}/kinds"), Some(&proof), None)?.refused(404, "JG1505", "the refused live wall was never founded")
}

/// The body that founded all three walls of a product in one request, each its own project, is still read: the answer names the live and
/// sandbox walls and the organization's products list the product with its live wall.
#[test]
fn compatible_a_product_founded_with_its_three_walls_in_one_request_is_still_made() -> Result<(), Failure> {
    let server = Server::start()?;
    let started = server.platform("POST", "/v1/platform/developer", Some(&json!({"account": "other@example.test", "organization": "Other Inc"})))?;
    let developer = started.text("developer", "the developer started")?;
    let organization = started.text("organization", "the developer started")?;
    let project = KeyedWall::own(server.issued(&Environment::Live)?)?;
    let live = KeyedWall::own(server.issued(&Environment::Live)?)?;
    let sandbox = KeyedWall::own(server.issued(&Environment::Sandbox)?)?;
    let body = json!({"developer": developer, "organization": organization, "name": "Whole", "project": project.body, "live": live.body, "sandbox": sandbox.body});
    let made = server.platform("POST", "/v1/platform/products", Some(&body))?;
    let named = |field: &str, wall: Uuid| made.body.get(field).and_then(Value::as_str) == Some(wall.to_string().as_str());
    if made.status != 200 || !named("project_wall", project.wall.wall) || !named("live_wall", live.wall.wall) || !named("sandbox_wall", sandbox.wall.wall) {
        return Err(Failure::unequal("the three walls named", &[project.wall.wall, live.wall.wall, sandbox.wall.wall], &made));
    }
    let listed: Reply = server.platform("GET", &format!("/v1/platform/products?organization={organization}"), None)?;
    let products = listed.body.get("products").and_then(Value::as_array).ok_or_else(|| Failure::missing("products", &listed))?;
    let shown_live = products.iter().find(|each| each.get("name").is_some()).and_then(|each| each.get("live_wall")).is_some_and(|stated| stated.get("stated").is_some());
    if products.len() == 1 && shown_live { Ok(()) } else { Err(Failure::missing("one product with its live wall stated", &listed)) }
}
