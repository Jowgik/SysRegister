//! A product made through the portal's routes with no key sent: the front founds the project wall with the product's keeper; the
//! developer orders their Sandbox and Production keys on the keys' route, which answers each secret once; its sandbox and live walls are
//! founded under the sealed project.

use crate::harness::{Reply, Server, now};
use base::id::{self, Uuid};
use contract::wire::Environment;
use serde_json::{Value, json};
use support::failure::Failure;
use support::project::key_order;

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
    pub(crate) fn of(server: &Server, account: &str) -> Result<Self, Failure> {
        let started = server.platform("POST", "/v1/platform/developer", Some(&json!({"account": account, "organization": "Notes Inc"})))?;
        Ok(Self { developer: id::parse(&started.text("developer", "the developer started")?)?, organization: id::parse(&started.text("organization", "the developer started")?)? })
    }

    /// The body of a product's creation whose project wall `project` sends no key, with `second` as the portal's second factor.
    pub(crate) fn creation(&self, project: &Value, second: Option<Value>) -> Value {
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
pub(crate) fn passed_now(server: &Server, wall: Uuid) -> Result<Value, Failure> {
    server.factor(wall, now()?.checked_sub(JUST_NOW).ok_or_else(|| Failure::overflow("a time just before now"))?)
}

/// A key of each of `environments` with the role `role` ordered for `developer`, each under its environment as the keys' route answers it.
pub(crate) fn ordered(server: &Server, product: Uuid, developer: Uuid, environments: &[&str], role: &str) -> Result<Value, Failure> {
    let mut keys = serde_json::Map::new();
    for environment in environments {
        let body = key_order(&developer, environment, role);
        let made = server.platform("POST", &format!("/v1/platform/products/{product}/keys"), Some(&body))?;
        let _secret = made.text("secret", "a key ordered")?;
        let _earlier = keys.insert(String::from(*environment), made.body);
    }
    Ok(Value::Object(keys))
}

/// A developer, their organization and a product whose project wall the front founded, with the keys the developer ordered.
pub(crate) struct Product {
    pub(crate) started: Started,
    pub(crate) id: Uuid,
    pub(crate) project: Uuid,
    /// The creation's reply.
    pub(crate) created: Reply,
    /// The developer's keys, each under its environment as the keys' route answered its order; none until one is ordered.
    pub(crate) ordered: Value,
}

impl Product {
    /// A developer started and a product made with a project wall that sends no key; the developer orders none.
    pub(crate) fn created(server: &Server) -> Result<Self, Failure> {
        Self::keyed(server, &[])
    }

    /// A developer started and a product made with a project wall that sends no key, then a read-write key of each of `environments`
    /// ordered by the developer on the keys' route.
    pub(crate) fn keyed(server: &Server, environments: &[&str]) -> Result<Self, Failure> {
        Self::keyed_as(server, environments, "read-write")
    }

    /// As `keyed`, each key with the role `role`.
    pub(crate) fn keyed_as(server: &Server, environments: &[&str], role: &str) -> Result<Self, Failure> {
        let started = Started::of(server, "dev@example.test")?;
        let project = server.issued(&Environment::Live)?;
        let factor = passed_now(server, project)?;
        let created = server.platform("POST", "/v1/platform/products", Some(&started.creation(&json!({"wall": project.to_string()}), Some(factor))))?;
        let product = id::parse(&created.text("product", "the product made")?)?;
        let ordered = ordered(server, product, started.developer, environments, role)?;
        Ok(Self { started, id: product, project, created, ordered })
    }

    /// The key of `which`, sandbox or production, as the reply to its order shows it.
    pub(crate) fn key(&self, which: &str) -> Result<&Value, Failure> {
        self.ordered.get(which).ok_or_else(|| Failure::missing("key ordered", which))
    }

    /// The secret of the key of `which`, as the reply to its order shows it.
    pub(crate) fn secret(&self, which: &str) -> Result<String, Failure> {
        self.key(which)?.get("secret").and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("secret of the key", which))
    }

    /// The developer's sandbox wall, founded by the front under the project once the sealer signed it.
    pub(crate) fn sandbox(&self, server: &Server) -> Result<Uuid, Failure> {
        let _signed = server.seal(self.project, &Environment::Live)?;
        let wall = server.issued(&Environment::Sandbox)?;
        let body = json!({"developer": self.started.developer.to_string(), "sandbox": {"wall": wall.to_string()}});
        let joined = server.platform("POST", &format!("/v1/platform/products/{}/members", self.id), Some(&body))?;
        if joined.text("sandbox_wall", "the sandbox wall founded")? != wall.to_string() {
            return Err(Failure::missing("sandbox wall", &joined));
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
    pub(crate) fn live(&self, server: &Server) -> Result<Uuid, Failure> {
        let _signed = server.seal(self.project, &Environment::Live)?;
        let wall = server.issued(&Environment::Live)?;
        let founded = server.platform("POST", &format!("/v1/platform/products/{}/live", self.id), Some(&self.live_body(wall, Some(passed_now(server, wall)?))))?;
        if founded.text("live_wall", "the live wall founded")? != wall.to_string() {
            return Err(Failure::missing("live wall", &founded));
        }
        Ok(wall)
    }
}
