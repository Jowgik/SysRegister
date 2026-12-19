//! A product made through the portal's routes with no key sent: the front founds the project wall with a one-time key, begins the
//! developer's Sandbox and Production keys on it and answers their secrets once; its sandbox and live walls are founded the same way
//! under the sealed project.

use crate::harness::{Reply, Server, now, shown};
use base::id::{self, Uuid};
use contract::wire::Environment;
use serde_json::{Value, json};

/// The engine's code of a second factor the portal never gave, or gave too long ago.
pub(crate) const SECOND_FACTOR: &str = "JG1515";

/// How long before now a second factor was passed, in microseconds: a second.
const JUST_NOW: i64 = 1_000_000;

/// A developer started on the platform: the developer and their organization.
pub(crate) struct Started {
    pub(crate) developer: Uuid,
    pub(crate) organization: Uuid,
}

impl Started {
    /// A developer of `account` started, with their organization.
    pub(crate) fn of(server: &Server, account: &str) -> Result<Self, String> {
        let started = server.platform("POST", "/v1/platform/developer", Some(&json!({"account": account, "organization": "Notes Inc"})))?;
        Ok(Self { developer: id::parse(&started.text("developer", "the developer started")?).map_err(shown)?, organization: id::parse(&started.text("organization", "the developer started")?).map_err(shown)? })
    }

    /// The body of a product's creation whose project wall `project` sends no key, with `second` as the portal's second factor.
    pub(crate) fn creation(&self, project: Value, second: Option<Value>) -> Value {
        let mut body = json!({"developer": self.developer.to_string(), "organization": self.organization.to_string(), "name": "Notes", "project": project});
        with_factor(&mut body, second);
        body
    }
}

/// `body` carrying the portal's second factor, when there is one.
pub(crate) fn with_factor(body: &mut Value, second: Option<Value>) {
    if let (Value::Object(fields), Some(factor)) = (body, second) {
        let _earlier = fields.insert(String::from("second_factor"), factor);
    }
}

/// The portal's word that a second factor was passed a second ago, for an act on `wall`.
pub(crate) fn passed_now(server: &Server, wall: Uuid) -> Result<Value, String> {
    server.factor(wall, now()?.checked_sub(JUST_NOW).ok_or_else(|| String::from("the time is before 1970"))?)
}

/// A developer, their organization and a product whose project wall the front founded with the developer's two keys.
pub(crate) struct Product {
    pub(crate) started: Started,
    pub(crate) product: Uuid,
    pub(crate) project: Uuid,
    /// The creation's reply, the one that carries the secrets.
    pub(crate) created: Reply,
}

impl Product {
    /// A developer started and a product made with a project wall that sends no key.
    pub(crate) fn created(server: &Server) -> Result<Self, String> {
        let started = Started::of(server, "dev@example.test")?;
        let project = server.issued(Environment::Live)?;
        let factor = passed_now(server, project)?;
        let created = server.platform("POST", "/v1/platform/products", Some(&started.creation(json!({"wall": project.to_string()}), Some(factor))))?;
        let product = id::parse(&created.text("product", "the product made")?).map_err(shown)?;
        Ok(Self { started, product, project, created })
    }

    /// The key of `which`, sandbox or production, as the creation's reply shows it.
    pub(crate) fn key(&self, which: &str) -> Result<&Value, String> {
        self.created.object("keys", "the product made")?.get(which).ok_or_else(|| format!("no {which} key in {:?}", self.created))
    }

    /// The secret of the key of `which`, as the creation's reply shows it.
    pub(crate) fn secret(&self, which: &str) -> Result<String, String> {
        self.key(which)?.get("secret").and_then(Value::as_str).map(String::from).ok_or_else(|| format!("no secret of the {which} key"))
    }

    /// The developer's sandbox wall, founded by the front under the project once the sealer signed it.
    pub(crate) fn sandbox(&self, server: &Server) -> Result<Uuid, String> {
        let _signed = server.seal(self.project, Environment::Live)?;
        let wall = server.issued(Environment::Sandbox)?;
        let body = json!({"developer": self.started.developer.to_string(), "sandbox": {"wall": wall.to_string()}});
        let joined = server.platform("POST", &format!("/v1/platform/products/{}/members", self.product), Some(&body))?;
        if joined.text("sandbox_wall", "the sandbox wall founded")? != wall.to_string() {
            return Err(format!("want the sandbox wall named, got {joined:?}"));
        }
        Ok(wall)
    }

    /// The body of the live wall's founding for `wall`, which sends no key, with `second` as the portal's second factor.
    pub(crate) fn live_body(&self, wall: Uuid, second: Option<Value>) -> Value {
        let mut body = json!({"developer": self.started.developer.to_string(), "live": {"wall": wall.to_string()}});
        with_factor(&mut body, second);
        body
    }

    /// The product's live wall, founded by the front under the project once the sealer signed it, with the portal's second factor.
    pub(crate) fn live(&self, server: &Server) -> Result<Uuid, String> {
        let _signed = server.seal(self.project, Environment::Live)?;
        let wall = server.issued(Environment::Live)?;
        let founded = server.platform("POST", &format!("/v1/platform/products/{}/live", self.product), Some(&self.live_body(wall, Some(passed_now(server, wall)?))))?;
        if founded.text("live_wall", "the live wall founded")? != wall.to_string() {
            return Err(format!("want the live wall named, got {founded:?}"));
        }
        Ok(wall)
    }
}
