//! A product made through the portal's routes with no key sent, as tests/keys/product.rs makes it, for the restart tests: its
//! developer, its project wall with the developer's two keys, and its sandbox and live walls founded later under the sealed project.

use crate::harness::{Server, now, shown};
use base::id::{self, Uuid};
use contract::wire::Environment;
use serde_json::{Value, json};

/// How long before now a second factor was passed, in microseconds: a second.
const JUST_NOW: i64 = 1_000_000;

/// A developer started on the platform: the developer and their organization.
pub(crate) struct Started {
    pub(crate) developer: Uuid,
    pub(crate) organization: Uuid,
}

impl Started {
    /// A developer of `account` started, with their organization.
    pub(crate) fn of(server: &Server<'_>, account: &str) -> Result<Self, String> {
        let started = server.platform("POST", "/v1/platform/developer", Some(&json!({"account": account, "organization": "Notes Inc"})))?;
        Ok(Self { developer: id::parse(&started.text("developer", "the developer started")?).map_err(shown)?, organization: id::parse(&started.text("organization", "the developer started")?).map_err(shown)? })
    }
}

/// The portal's word that a second factor was passed a second ago, for an act on `wall`.
fn passed_now(server: &Server<'_>, wall: Uuid) -> Result<Value, String> {
    server.factor(wall, now()?.checked_sub(JUST_NOW).ok_or_else(|| String::from("the time is before 1970"))?)
}

/// A developer, their organization and a product whose project wall the front founded with the developer's two keys.
pub(crate) struct Product {
    pub(crate) started: Started,
    pub(crate) product: Uuid,
    pub(crate) project: Uuid,
    /// The creation's reply, the one that carries the secrets.
    created: Value,
}

impl Product {
    /// `name` made for a developer already `started`, with a project wall that sends no key.
    pub(crate) fn made(server: &Server<'_>, started: Started, name: &str) -> Result<Self, String> {
        let project = server.issued(Environment::Live)?;
        let body = json!({
            "developer": started.developer.to_string(),
            "organization": started.organization.to_string(),
            "name": name,
            "project": {"wall": project.to_string()},
            "second_factor": passed_now(server, project)?,
        });
        let created = server.platform("POST", "/v1/platform/products", Some(&body))?;
        let product = id::parse(&created.text("product", "the product made")?).map_err(shown)?;
        Ok(Self { started, product, project, created: created.body })
    }

    /// A developer started and a product made.
    pub(crate) fn created(server: &Server<'_>) -> Result<Self, String> {
        Self::made(server, Started::of(server, "dev@example.test")?, "Notes")
    }

    /// The secret of the key of `which`, sandbox or production, as the creation's reply shows it, once.
    pub(crate) fn secret(&self, which: &str) -> Result<String, String> {
        self.created.get("keys").and_then(|keys| keys.get(which)).and_then(|key| key.get("secret")).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("no secret of the {which} key in {:?}", self.created))
    }

    /// The developer's sandbox wall, founded by the front under the project once the sealer signed it.
    pub(crate) fn sandbox(&self, server: &Server<'_>) -> Result<Uuid, String> {
        let _signed = server.seal(self.project, Environment::Live)?;
        let wall = server.issued(Environment::Sandbox)?;
        let body = json!({"developer": self.started.developer.to_string(), "sandbox": {"wall": wall.to_string()}});
        let joined = server.platform("POST", &format!("/v1/platform/products/{}/members", self.product), Some(&body))?;
        if joined.text("sandbox_wall", "the sandbox wall founded")? != wall.to_string() {
            return Err(format!("want the sandbox wall named, got {joined:?}"));
        }
        Ok(wall)
    }

    /// The product's live wall, founded by the front under the project once the sealer signed it, with the portal's second factor.
    pub(crate) fn live(&self, server: &Server<'_>) -> Result<Uuid, String> {
        let _signed = server.seal(self.project, Environment::Live)?;
        let wall = server.issued(Environment::Live)?;
        let body = json!({"developer": self.started.developer.to_string(), "live": {"wall": wall.to_string()}, "second_factor": passed_now(server, wall)?});
        let founded = server.platform("POST", &format!("/v1/platform/products/{}/live", self.product), Some(&body))?;
        if founded.text("live_wall", "the live wall founded")? != wall.to_string() {
            return Err(format!("want the live wall named, got {founded:?}"));
        }
        Ok(wall)
    }
}
