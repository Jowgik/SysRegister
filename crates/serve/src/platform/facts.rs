//! The read of a platform wall unit's current facts.

use crate::Front;
use base::fact::FactValue;
use base::id::Uuid;
use contract::refusal::Refusal;
use record::fact::Stance;
use std::collections::BTreeMap;

impl Front {
    /// The current facts of `unit` on the platform wall, by attribute.
    pub(super) async fn platform_facts(&self, unit: Uuid) -> Result<BTreeMap<Uuid, FactValue>, Refusal> {
        let opened = self.opened(self.platform.wall()).await?;
        let rows = self.live.current_facts(&opened.writer, unit).await?;
        Ok(rows.iter().filter(|row| matches!(row.stance(), Stance::Assert)).map(|row| (row.attribute(), row.value().clone())).collect())
    }
}
