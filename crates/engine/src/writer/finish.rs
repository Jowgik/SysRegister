//! Ends the batches in flight.

use super::applying::Applying;
use super::message::Pending;
use super::pipe::{self, Woken};
use crate::refusal::Refusal;
use std::collections::VecDeque;

impl Applying {
    /// Wait until every batch in flight has ended, collect the answers of those that committed, and recover from the first failure.
    ///
    /// # Errors
    /// `WriterCrashed` when a writer task ended with its batch unreported; as `recover`.
    pub(super) async fn finish(&mut self, again: &mut VecDeque<Pending>) -> Result<(), Refusal> {
        loop {
            match self.pipe.settling() {
                pipe::Settling::Settled => break,
                pipe::Settling::Flying => match self.pipe.wake(None).await {
                    Woken::Done(done) => self.pipe.settle(done)?,
                    Woken::Lost | Woken::Command(_) => return Err(Refusal::WriterCrashed),
                },
            }
        }
        self.released();
        self.destroy_committed().await;
        self.recover(again).await
    }
}
