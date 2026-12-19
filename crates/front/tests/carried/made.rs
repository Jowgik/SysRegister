//! What the carried-ids tests make through the portal's routes: a developer started under carried ids, a product founded under a carried
//! id with no key sent (the front founds the project wall and answers the developer's two keys once), its sandbox and live walls founded
//! under the sealed project, a unit started by a key, and the products an organization holds as the platform lists them.

use crate::harness::{Developer, Reply, Server, Where, now, shown};
use base::fact::FactValue;
use base::id::{self, Uuid};
use engine::command::{Command, Starting};
use contract::founding::Founder;
use contract::state::State;
use contract::wire::{Environment, base64};
use serde_json::{Value, json};

/// How long before now a second factor was passed, in microseconds: a second.
const JUST_NOW: i64 = 1_000_000;

/// The route that starts a developer.
pub(crate) const DEVELOPER: &str = "/v1/platform/developer";

/// The route that adds a product.
pub(crate) const PRODUCTS: &str = "/v1/platform/products";

/// The three ids a product's creation carries, issued as the platform wall issues them.
#[derive(Debug, Clone)]
pub(crate) struct Ids {
    pub(crate) developer: Uuid,
    pub(crate) organization: Uuid,
    pub(crate) product: Uuid,
}

impl Ids {
    /// Three ids issued now.
    pub(crate) fn issued() -> Self {
        Self { developer: id::issue(), organization: id::issue(), product: id::issue() }
    }

    /// The body of a developer's start under the developer's id and the organization's.
    pub(crate) fn developer_body(&self, account: &str, organization: &str) -> Value {
        json!({"account": account, "organization": organization, "carried": {"developer": self.developer.to_string(), "organization": self.organization.to_string()}})
    }

    /// The developer started under these ids, the front's answer.
    pub(crate) fn start(&self, server: &Server<'_>, account: &str, organization: &str) -> Result<Reply, String> {
        server.platform("POST", DEVELOPER, Some(&self.developer_body(account, organization)))
    }

    /// The body of the product's creation under its id, whose project wall `project` sends no key, with `second` as the portal's second factor.
    pub(crate) fn product_body(&self, name: &str, project: Uuid, second: Value) -> Value {
        json!({
            "developer": self.developer.to_string(),
            "organization": self.organization.to_string(),
            "name": name,
            "product": self.product.to_string(),
            "project": {"wall": project.to_string()},
            "second_factor": second,
        })
    }

    /// The product founded under its id: a project wall issued now, the portal's second factor for it, and the front's answer.
    pub(crate) fn found(&self, server: &Server<'_>, name: &str) -> Result<(Uuid, Reply), String> {
        let project = server.issued(Environment::Live)?;
        let body = self.product_body(name, project, passed_now(server, project)?);
        Ok((project, server.platform("POST", PRODUCTS, Some(&body))?))
    }

    /// The developer's sandbox wall, founded by the front under the project once the sealer signed it.
    pub(crate) fn sandbox(&self, server: &Server<'_>, project: Uuid) -> Result<Uuid, String> {
        let _signed = server.seal(project, Environment::Live)?;
        let wall = server.issued(Environment::Sandbox)?;
        let body = json!({"developer": self.developer.to_string(), "sandbox": {"wall": wall.to_string()}});
        let joined = server.platform("POST", &format!("{PRODUCTS}/{}/members", self.product), Some(&body))?;
        if joined.text("sandbox_wall", "the sandbox wall founded")? != wall.to_string() {
            return Err(format!("want the sandbox wall named, got {joined:?}"));
        }
        Ok(wall)
    }

    /// The product's live wall, founded by the front under the project once the sealer signed it, with the portal's second factor.
    pub(crate) fn live(&self, server: &Server<'_>, project: Uuid) -> Result<Uuid, String> {
        let _signed = server.seal(project, Environment::Live)?;
        let wall = server.issued(Environment::Live)?;
        let body = json!({"developer": self.developer.to_string(), "live": {"wall": wall.to_string()}, "second_factor": passed_now(server, wall)?});
        let founded = server.platform("POST", &format!("{PRODUCTS}/{}/live", self.product), Some(&body))?;
        if founded.text("live_wall", "the live wall founded")? != wall.to_string() {
            return Err(format!("want the live wall named, got {founded:?}"));
        }
        Ok(wall)
    }
}

/// The portal's word that a second factor was passed a second ago, for an act on `wall`.
pub(crate) fn passed_now(server: &Server<'_>, wall: Uuid) -> Result<Value, String> {
    server.factor(wall, now()?.checked_sub(JUST_NOW).ok_or_else(|| String::from("the time is before 1970"))?)
}

/// The secret of the key of `which`, sandbox or production, as a creation's reply shows it, once.
pub(crate) fn secret(created: &Reply, which: &str) -> Result<String, String> {
    created.body.get("keys").and_then(|keys| keys.get(which)).and_then(|key| key.get("secret")).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("no secret of the {which} key in {created:?}"))
}

/// A unit of the project's Agent kind started at `at`, signed by `developer`'s key: the act's reply. Every wall of a product carries the
/// project's Agent kind, so the one start serves the project wall and the walls under it.
pub(crate) fn started_unit(server: &Server<'_>, developer: &Developer, at: Where, project: Uuid) -> Result<Reply, String> {
    let starting = Starting::of_version(&Founder::agent_kind(project).map_err(shown)?).map_err(shown)?.stating(State::Active.stated().map_err(shown)?);
    let command = Command::new(developer.signer(at.clone())?, String::from("starts a unit"), Vec::new()).map_err(shown)?.starting(starting);
    developer.act(server, at, &command)
}

/// What the platform lists of one product of an organization: its name as the wire shows a stated fact, and whether its project wall
/// and its live wall are stated.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Listed {
    pub(crate) name: String,
    pub(crate) project_wall: bool,
    pub(crate) live_wall: bool,
}

/// The products the platform lists for `organization`, each with its id.
pub(crate) fn listed(server: &Server<'_>, organization: Uuid) -> Result<Vec<(Uuid, Listed)>, String> {
    let reply = server.platform("GET", &format!("{PRODUCTS}?organization={organization}"), None)?;
    if reply.status != 200 {
        return Err(format!("the products: want 200, got {reply:?}"));
    }
    let products = reply.body.get("products").and_then(Value::as_array).ok_or_else(|| format!("no products in {reply:?}"))?;
    let stated = |shown_fact: &Value| shown_fact.get("stated").is_some();
    let mut each = Vec::new();
    for product in products {
        let unit = id::parse(product.get("product").and_then(Value::as_str).ok_or_else(|| format!("no product id in {product}"))?).map_err(shown)?;
        let field = |name: &str| product.get(name).ok_or_else(|| format!("no {name} in {product}"));
        let name = field("name")?.get("stated").and_then(Value::as_str).ok_or_else(|| format!("no stated name in {product}"))?.to_owned();
        each.push((unit, Listed { name, project_wall: stated(field("project_wall")?), live_wall: stated(field("live_wall")?) }));
    }
    Ok(each)
}

/// A name as the wire shows a stated fact.
pub(crate) fn name_shown(name: &str) -> Result<String, String> {
    Ok(base64(&FactValue::text(name).map_err(shown)?.encode()))
}
