//! Opens sensitive values for the service role.

use super::applying::Applying;
use crate::refusal::Refusal;
use base::id::Uuid;

impl Applying {
    /// The values of `rows` opened under the wall's wrapping key, read through the one opening path (`Opening`).
    pub(super) async fn revealed(&self, role: &crate::opening::ServiceRole, unit: Uuid, rows: &[crate::opening::SealedRow]) -> Result<crate::opening::Revealed, Refusal> {
        let wrap = self.keys.wrap_key(self.wall).await?;
        crate::opening::Opening::of(&self.memory, &wrap).reveal(role, unit, rows)
    }
}
