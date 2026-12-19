//! The list of an organization's products.

use super::stated::Stated;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::attributes::{LIVE_WALL, NAME, ORGANIZATION, PROJECT_WALL};
use contract::refusal::Refusal;
use serde_json::json;

impl Front {
    /// `GET /v1/platform/products?organization={id}`: every product the organization holds, from the platform wall's facts.
    pub(crate) async fn products(&self, organization: Uuid) -> Result<Reply, Refusal> {
        let mut listed = Vec::new();
        for unit in self.units_stating(ORGANIZATION, organization).await? {
            let facts = self.platform_facts(unit).await?;
            let shown = |attribute: Uuid| Stated::of(&facts, attribute).shown();
            listed.push(json!({"product": unit.to_string(), "name": shown(NAME), "project_wall": shown(PROJECT_WALL), "live_wall": shown(LIVE_WALL)}));
        }
        Ok(Reply::ok(json!({"organization": organization.to_string(), "products": listed})))
    }
}
