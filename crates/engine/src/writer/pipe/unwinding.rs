//! Taking a batch apart after its run failed.

use super::ended::Ended;
use super::finished::Finished;
use super::flight::Flight;
use crate::refusal::Refusal;
use crate::writer::{Pending, Snap};
use std::collections::VecDeque;

impl Flight {
    /// How the batch ended.
    fn cause(&self) -> Refusal {
        // Only the first batch that did not commit is unwound, once every batch has ended: it failed with its own cause. A batch
        // that committed, was dropped or never reported is no failure of its own: each is refused by its case.
        match &self.finished {
            Ended::Finished(Finished::Failed(cause)) => cause.clone(),
            Ended::Finished(Finished::Committed) => Refusal::UnwoundBatchCommitted,
            Ended::Finished(Finished::Dropped) => Refusal::UnwoundBatchDropped,
            Ended::Flying => Refusal::UnwoundBatchFlying,
        }
    }

    /// The batch's commands put back at the front of `again`, in their order, to be decided again.
    pub(in crate::writer) fn requeue(self, again: &mut VecDeque<Pending>) {
        for pending in self.commands.into_iter().rev() {
            again.push_front(pending);
        }
    }

    /// The batch that did not commit, taken apart for its recovery: how it ended, the decider's state before it and its commands.
    pub(in crate::writer) fn unwound(self) -> Unwound {
        Unwound { cause: self.cause(), snap: self.snap, commands: self.commands }
    }
}

/// A batch that did not commit, taken apart (`Flight::unwound`).
#[derive(Debug)]
pub struct Unwound {
    /// How it ended.
    pub(in crate::writer) cause: Refusal,
    /// The decider's state before it.
    pub(in crate::writer) snap: Snap,
    /// Its commands, in their order.
    pub(in crate::writer) commands: Vec<Pending>,
}
