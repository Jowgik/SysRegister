//! The writer of a wall that is open.

use crate::refusal::Refusal;
use crate::walls::door::Walls;
use crate::writer::Writer;
use transaction::Header;

impl Walls {
    /// The writer of the wall a recorded transaction `by` belongs to: the wall is the one its header holds, never an id a
    /// caller names.
    ///
    /// # Errors
    /// `WallNotOpen` when the wall has none.
    pub async fn writer(&self, by: &Header<crate::cause::Cause, base::mark::Read>) -> Result<Writer, Refusal> {
        self.open.lock().await.get(&by.wall()).cloned().ok_or(Refusal::WallNotOpen)
    }
}
