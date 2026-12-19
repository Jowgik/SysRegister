//! What a proven reader reaches, as the wall's writer decides it.

use super::reader::Reader;
use base::id::Uuid;
use contract::refusal::Refusal;
use engine::grant::ReadScope;

impl Reader {
    /// What this reader may see of `units` (the one unit of a single read, or every unit a list would list), as the wall's writer
    /// decides it from its memory.
    ///
    /// # Errors
    /// The node unit's `NotGranted` when an agent holds no read grant; the writer's refusals.
    pub(crate) async fn scope(&self, units: Vec<Uuid>) -> Result<ReadScope, Refusal> {
        Ok(self.writer.read_scope(self.by.clone(), units).await?)
    }

    /// How many units of each kind this reader reaches, by the kind's name, as the wall's writer counts them from its memory.
    ///
    /// # Errors
    /// The node unit's `NotGranted` when an agent holds no read grant; the writer's refusals.
    pub(crate) async fn unit_counts(&self) -> Result<std::collections::BTreeMap<String, usize>, Refusal> {
        Ok(self.writer.unit_counts(self.by.clone()).await?)
    }
}
