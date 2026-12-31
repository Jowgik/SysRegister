//! A product whose developer holds one Sandbox key of each role a test names, with its sandbox wall founded.

use crate::harness::{Server, now};
use base::id::{self, Uuid};
use contract::wire::Environment;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use support::failure::Failure;

/// The secrets of a product's Sandbox keys, each under its key's role.
pub(crate) struct Product {
    secrets: BTreeMap<String, String>,
}

impl Product {
    /// A developer started, their product made, a Sandbox key ordered for each of `roles` with its name, reason, tag and role, and the
    /// sandbox wall founded under the sealed project, which begins every one of those keys on it.
    pub(crate) fn with_roles(server: &Server, roles: &[&str]) -> Result<Self, Failure> {
        let started = server.platform("POST", "/v1/platform/developer", Some(&json!({"account": "dev@example.test", "organization": "Notes Inc"})))?;
        let developer = started.text("developer", "the developer started")?;
        let project = server.issued(&Environment::Live)?;
        let creation = json!({
            "developer": developer,
            "organization": started.text("organization", "the developer started")?,
            "name": "Notes",
            "project": {"wall": project.to_string()},
            "second_factor": server.factor(project, now()?)?,
        });
        let product: Uuid = id::parse(&server.platform("POST", "/v1/platform/products", Some(&creation))?.text("product", "the product made")?)?;
        let mut secrets = BTreeMap::new();
        for role in roles {
            let order: Value = json!({
                "developer": developer,
                "environment": "sandbox",
                "name": format!("the {role} key"),
                "reason": format!("holds the role {role}"),
                "tag": "service",
                "role": role,
            });
            let key = server.platform("POST", &format!("/v1/platform/products/{product}/keys"), Some(&order))?;
            let _none_before = secrets.insert(String::from(*role), key.text("secret", role)?);
        }
        let _signed = server.seal(project, &Environment::Live)?;
        let wall = server.issued(&Environment::Sandbox)?;
        let joining = json!({"developer": developer, "sandbox": {"wall": wall.to_string()}});
        let joined = server.platform("POST", &format!("/v1/platform/products/{product}/members"), Some(&joining))?;
        if joined.text("sandbox_wall", "the sandbox wall founded")? == wall.to_string() { Ok(Self { secrets }) } else { Err(Failure::missing("sandbox wall", &joined)) }
    }

    /// The secret of the key of `role`.
    pub(crate) fn secret(&self, role: &str) -> Result<&str, Failure> {
        self.secrets.get(role).map(String::as_str).ok_or_else(|| Failure::missing("key of the role", role))
    }
}
