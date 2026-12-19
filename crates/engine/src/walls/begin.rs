//! The beginning of a database transaction of one wall.

use crate::refusal::Refusal;
use crate::store::Work;
use crate::walls::door::Walls;
use crate::writer::Writer;
use base::id::Uuid;

impl Walls {
    /// Begin one database transaction of the wall `by` serves: the wall is the one the engine gave its writer, never an id a
    /// caller names.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub(crate) async fn begin(&self, by: &Writer) -> Result<Work, Refusal> {
        self.begin_of(by.wall()).await
    }

    /// Begin one database transaction of `wall`, for the engine's own start of a wall.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub(super) async fn begin_of(&self, wall: Uuid) -> Result<Work, Refusal> {
        Work::begin(&self.pool, wall, &self.keys).await
    }
}
