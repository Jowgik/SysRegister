//! The order the batches of a run commit in.

use super::failure::Failure;
use super::progress::Progress;
use super::turn::Turn;
use crate::refusal::Refusal;
use tokio::sync::watch;

/// What a run's order lets a batch do: wait for its turn, and say that it committed or failed.
pub(super) trait Ordered {
    /// Wait until batch number `wanted` has committed, or until a batch before `id` has failed.
    async fn until(&self, id: u64, wanted: u64) -> Result<Turn, Refusal>;

    /// Whether batch `id` may go on now: dropped when a batch before it has failed already.
    fn turn_now(&self, id: u64) -> Turn;

    /// Note that batch `id` committed.
    fn commit(&self, id: u64);

    /// Note that batch `id` failed, when no batch before it has.
    fn fail(&self, id: u64);
}

impl Ordered for watch::Sender<Progress> {
    async fn until(&self, id: u64, wanted: u64) -> Result<Turn, Refusal> {
        let mut seen = self.subscribe();
        let reached = seen.wait_for(|progress| progress.committed >= wanted || progress.failed.turn(id) == Turn::Dropped).await.map_err(|_ended| Refusal::WriterCrashed)?;
        Ok(reached.failed.turn(id))
    }

    fn turn_now(&self, id: u64) -> Turn {
        self.borrow().failed.turn(id)
    }

    fn commit(&self, id: u64) {
        self.send_modify(|progress| progress.committed = id);
    }

    fn fail(&self, id: u64) {
        self.send_modify(|progress| match progress.failed {
            Failure::At(first) if first < id => {}
            Failure::At(_) | Failure::None => progress.failed = Failure::At(id),
        });
    }
}
