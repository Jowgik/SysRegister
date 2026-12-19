//! Where a wall's chain ends as stored.

use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Writer;
use seal::tip::Last as Chained;

/// The seal of a wall as the engine reads it back.
impl Walls {
    /// Where the chain of the wall `by` serves ends as stored: no block yet, or the last block's number and head.
    ///
    /// # Errors
    /// As `Work::resume`.
    pub async fn last_of(&self, by: &Writer) -> Result<Chained, Refusal> {
        let mut work = self.begin(by).await?;
        let tip = work.resume(self.anchor().heads(), self.anchor().key()).await?;
        work.rollback().await?;
        Ok(tip.last())
    }
}
