//! The reading of a wall's issue from the platform wall.

use super::attributes::ISSUED_ENVIRONMENT;
use super::stated::Stated;
use crate::Front;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::Environment;

impl Front {
    /// The environment `wall`, not founded yet, was issued in, as its `WallIssue` unit on the platform wall states it, or none when the
    /// platform wall holds no issue of it. The unit's id is the wall's (`issue_stated`), so this is one keyed read of the record, the same
    /// before and after a restart of the front (ADR 0023, Shape C; design.md section 8).
    ///
    /// # Errors
    /// `WallUnknown` for a wall founded already, whether its open stands or was refused; `FactOutsideVersion` for a value that is not text;
    /// `EnvironmentUnknown` for a name the contract does not declare; the refusals of reading the platform wall's facts.
    pub(crate) async fn issue_held(&self, wall: Uuid) -> Result<Option<Environment>, Refusal> {
        if self.opened.lock().await.contains_key(&wall) {
            return Err(Refusal::WallUnknown);
        }
        let facts = self.platform_facts(wall).await?;
        match Stated::of(&facts, ISSUED_ENVIRONMENT) {
            Stated::Value(named) => {
                let written = serde_json::Value::from(named.text_or(Refusal::FactOutsideVersion)?);
                serde_json::from_value(written).map(Some).map_err(|_undeclared| Refusal::EnvironmentUnknown)
            }
            Stated::Unstated => Ok(None),
        }
    }
}
