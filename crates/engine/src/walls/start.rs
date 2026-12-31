//! The start of a wall's one writer.

use crate::refusal::Refusal;
use crate::store::Work;
use crate::walls::door::Walls;
use crate::writer::{Clock, Writer};
use base::id::Uuid;
use std::sync::Arc;

impl Walls {
    /// Start the wall's one writer, with the clock it takes its times from. It starts from the wall's last transaction time
    /// and the tips of its chain of blocks and of its log of refusal units, all read in one database transaction of the wall.
    ///
    /// # Errors
    /// `WallAlreadyOpen` when the wall has a writer; otherwise the refusal of reading the wall's last time or its last block.
    pub(super) async fn start(&self, wall: Uuid, clock: Clock) -> Result<Writer, Refusal> {
        let mut open = self.open.lock().await;
        if open.contains_key(&wall) {
            return Err(Refusal::WallAlreadyOpen);
        }
        let mut work = Work::begin_around(&self.pool, wall, &self.keys).await?;
        let last = work.last_time().await?;
        let tip = work.resume_both(self.anchor.heads(), self.anchor.key()).await?;
        work.rollback().await?;
        // The writer's start holds the whole of what its task will hold and the audit of the wall, so it is kept on the heap here, at its one
        // caller: whoever founds or reopens a wall holds a pointer to it.
        let writer = Box::pin(Writer::start(self.pool.clone(), Arc::clone(&self.keys), self.anchor.clone(), wall, clock, last, tip)).await?;
        let _first = open.insert(wall, writer.clone());
        Ok(writer)
    }
}
