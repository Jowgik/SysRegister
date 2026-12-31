//! Sends the writer's batches.

use super::applying::Applying;
use super::fault::{Failed, Fault, Faulted};
use super::message::Pending;
use super::stage::Staged;
use crate::refusal::Refusal;
use base::limits::WALL_BATCH_ACTS;
use std::collections::VecDeque;

impl Applying {
    /// Take the commands of one batch from `waiting`, all that wait up to `WALL_BATCH_ACTS`, and send them (`start`). A writer that
    /// is told to decide one command to a batch (`solo`) takes one.
    pub(super) async fn launch(&mut self, waiting: &mut VecDeque<Pending>) -> Result<(), Refusal> {
        // A writer told to decide one command to a batch counts down to 0; at 0 it takes all that wait, up to `WALL_BATCH_ACTS`.
        let taken = match self.solo.checked_sub(1) {
            Some(rest) => {
                self.solo = rest;
                1
            }
            None => WALL_BATCH_ACTS,
        };
        // The commands that wait, from the front, up to `taken`: fewer when fewer wait.
        let batch: Vec<Pending> = std::iter::from_fn(|| waiting.pop_front()).take(taken).collect();
        self.start(batch).await
    }

    /// One batch: each command decided in turn, its rows staged in the batch's one sheet; at the batch's end the wall's root is
    /// updated once and every commit is sealed under it, each after the one before (`close`). The sheet is then given to the
    /// connection that reads its time (`Pipe`), which sends it to the database whole, one insert for each table, in one statement, so
    /// the batch is atomic; it commits in its turn, after the batches decided before it. The answers are given when it has committed
    /// (`release`). When a command fails in the engine, the batch is dropped unsent (`fault`).
    async fn start(&mut self, batch: Vec<Pending>) -> Result<(), Refusal> {
        if batch.is_empty() {
            return Ok(());
        }
        let snap = self.snap();
        let writer = match self.pipe.reserve() {
            Ok(writer) => writer,
            // The writer stops: the batch is held as the one not sent, so its callers are told why (`run`).
            Err(stopping) => {
                self.fault = Faulted::Fault(Box::new(Fault { failure: Failed::Batch(stopping.clone()), commands: batch, snap }));
                return Err(stopping);
            }
        };
        match self.staged(&batch).await {
            Ok(Staged { done, sheet }) => self.pipe.send(writer, batch, done, snap, sheet).await,
            Err(failure) => {
                self.pipe.give_back(writer);
                self.fault = Faulted::Fault(Box::new(Fault { failure, commands: batch, snap }));
                Ok(())
            }
        }
    }

    /// One batch decided and sent, and everything in flight ended, with its answers collected: for a batch of its own (a replay's,
    /// the acts a kind starts), decided with nothing in flight. When it fails, the commands are put back in `again` (`recover`).
    pub(super) async fn batch(&mut self, batch: Vec<Pending>, again: &mut VecDeque<Pending>) -> Result<(), Refusal> {
        self.start(batch).await?;
        self.finish(again).await
    }
}
