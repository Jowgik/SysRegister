//! Reads the record of the wall a writer serves.

use crate::recorded::Record;
use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Writer;

impl Record {
    /// The record of the wall `by` serves, read from the store through the units' own types.
    ///
    /// # Errors
    /// The database's refusal; `CommandUnsealed` when a stored command names an
    /// act no block names.
    pub async fn read(walls: &Walls, by: &Writer) -> Result<Self, Refusal> {
        let mut work = walls.begin(by).await?;
        let read = Self::read_in(&mut work, by.wall()).await;
        work.ended(read).await
    }
}
