//! Erases what a granted agent asks.

use super::applying::Applying;
use crate::refusal::Refusal;
use crate::store::Work;
use action::operation::Operation;
use base::id::Uuid;

impl Applying {
    /// Destroy the key of each fact row of `erasure`'s unit, of every fact it names, that this wall holds, by `agent`. The
    /// record's rows are not changed: the values' keys in the key service are, so the rows stay and the values no longer open
    /// (design.md section 10, ADR 0012). The caller must hold the wall's `Erase` grant, the operation that destroys those keys; any
    /// other grant or none is `EraseNotGranted`. Every fact named must be one the wall's kinds in force mark sensitive, checked in
    /// the writer's turn before any key is touched, or the erasure is refused whole.
    ///
    /// # Errors
    /// `EraseNotGranted` when the agent holds no such grant; `EraseNotSensitive` when a fact named is not marked sensitive; the
    /// database's refusal of the select; the key service's refusal of a value it cannot destroy. Returns how many fact rows' keys
    /// were destroyed.
    pub(super) async fn erase(&self, agent: Uuid, erasure: crate::keys::Erasure) -> Result<u64, Refusal> {
        if !self.memory.held_by(agent).values().any(|row| row.operation() == Operation::Erase) {
            return Err(Refusal::EraseNotGranted);
        }
        let erasure = erasure.sensitive(&self.memory.kinds().sensitive_attributes())?;
        let mut work = Work::begin(&self.pool, self.wall, &self.keys).await?;
        let rows = Self::erased_rows(&mut work, self.wall, &erasure).await?;
        self.destroy(&erasure, rows).await
    }
}
