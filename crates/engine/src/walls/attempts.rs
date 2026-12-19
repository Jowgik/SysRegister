//! The audit's read of a wall's attempts.

use crate::refusal::Refusal;
use crate::store::Work;
use crate::walls::door::Walls;
use crate::writer::Writer;

impl Walls {
    /// The attempts table of the wall `by` serves, as the audit reads it: the rows whose tag holds, and each row whose tag fails,
    /// named (design.md E4; Decided 2026-11-15c). It is the table's one read: no decision reads it.
    ///
    /// # Errors
    /// The database's refusal, or the refusal of a row that cannot be read.
    pub async fn attempts(&self, by: &Writer) -> Result<crate::attempts::Audited, Refusal> {
        let mut work = Work::begin_around(&self.pool, by.wall(), &self.keys).await?;
        let audited = crate::attempts::Audited::read(&mut work).await;
        work.ended(audited).await
    }
}
