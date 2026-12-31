//! Recovers from a batch that did not commit.

use super::applying::{Applying, Reading};
use super::fault::{Failed, Fault, Faulted};
use super::heard::Heard;
use super::message::Pending;
use crate::refusal::Refusal;
use crate::sealing::held;
use std::collections::VecDeque;

impl Applying {
    /// The first batch that did not commit, or the command that failed in the engine when every batch before it did: the state
    /// of the writer is put back to what it was before that batch, the batches after it, which were decided on what it changed, are
    /// put back to be decided again, and the failure is answered as `after_failure` does.
    pub(super) async fn recover(&mut self, again: &mut VecDeque<Pending>) -> Result<(), Refusal> {
        let mut flight = self.pipe.end_run()?;
        let fault = std::mem::replace(&mut self.fault, Faulted::Clear);
        let Some((_id, failed)) = flight.pop_first() else {
            if let Faulted::Fault(held) = fault {
                let Fault { failure, commands, snap } = *held;
                self.rewind(snap);
                let answers = self.after_failure(failure, commands, again).await?;
                self.heard.extend(answers);
            }
            return Ok(());
        };
        // A fault after the failed batch was decided on the memory that batch changed, which `rewind` puts back below: its failure
        // and its state are of a memory that no longer stands, so its commands are decided again from the memory put back, and a
        // failure that still holds is met there anew, from the same commands.
        if let Faulted::Fault(held) = fault {
            let Fault { failure: _decided_on_a_dropped_memory, commands, snap: _after_the_failed_batch } = *held;
            for pending in commands.into_iter().rev() {
                again.push_front(pending);
            }
        }
        for batch in flight.into_values().rev() {
            batch.requeue(again);
        }
        let unwound = failed.unwound();
        self.rewind(unwound.snap);
        let answers = self.after_failure(Failed::Batch(unwound.cause), unwound.commands, again).await?;
        self.heard.extend(answers);
        Ok(())
    }

    /// What is done once a batch failed, its writer's state put back: the wall is read again (a writer that cannot read its wall
    /// again stops; every command of the batch is answered first: the failing one with its own failure, the others with the failure of
    /// the read, so no answer is lost), the failing command is answered with its failure, and the others are put back to be decided
    /// again, in their order, ahead of any that wait, as the next batch. When the database refuses the batch's statement, the rows of
    /// no command are known to be the cause: the commands are put back and decided one to a batch (`solo`), so the command whose rows
    /// the database refuses is the one answered with the refusal. A command that touches a unit held out is refused with
    /// `Held::UnitHeldOut` and the refusal recorded; the others are decided as always. A failing row tag is audited after the batch is
    /// dropped: the units it touches are held out and the wall goes on.
    async fn after_failure(&mut self, failure: Failed, batch: Vec<Pending>, again: &mut VecDeque<Pending>) -> Result<Vec<Heard>, Refusal> {
        // One command's rows are the whole batch: the database's refusal of them is its.
        let failure = match failure {
            Failed::Batch(cause) if batch.len() == 1 => Failed::Command(0, cause),
            other @ (Failed::Batch(_) | Failed::Command(..)) => other,
        };
        let was = self.reading.clone();
        if let Err(unread) = self.reload().await {
            for (index, Pending { command: _, arrival: _, answer }) in batch.into_iter().enumerate() {
                let heard = match &failure {
                    Failed::Command(at, cause) if *at == index => Err(cause.clone()),
                    Failed::Command(..) | Failed::Batch(_) => Err(unread.clone()),
                };
                self.told(answer, heard);
            }
            return Err(unread);
        }
        if let Err(unread) = self.refresh_tip().await {
            for (index, Pending { command: _, arrival: _, answer }) in batch.into_iter().enumerate() {
                let heard = match &failure {
                    Failed::Command(at, cause) if *at == index => Err(cause.clone()),
                    Failed::Command(..) | Failed::Batch(_) => Err(unread.clone()),
                };
                self.told(answer, heard);
            }
            return Err(unread);
        }
        let mut answers = Vec::new();
        let mut put_back = Vec::new();
        match failure {
            Failed::Command(at, cause) => {
                let tag_failed = matches!(cause, Refusal::RowTagFailed);
                // The first failure of a row's tag makes the writer aware of it: the command that met it is decided again, reading
                // around the rows that fail, with the units they touch held out; a failure it meets when already aware is its answer.
                let retry = tag_failed && was == Reading::Whole && self.reading == Reading::AroundFailing;
                // A command that met a failing row and touches a unit held out now is decided again: its refusal is recorded.
                let touches_held = batch.get(at).is_some_and(|Pending { command, arrival: _, answer: _ }| command.parsed(self.memory.kinds()).is_ok_and(|read| held::Hold::of(&self.held, &self.failing).touches(&read.touched())));
                let decide_again = retry || (tag_failed && touches_held);
                for (index, Pending { command, arrival, answer }) in batch.into_iter().enumerate() {
                    if index == at && !decide_again {
                        answers.push(Heard { outcome: Err(cause.clone()), answer });
                    } else {
                        put_back.push(Pending { command, arrival, answer });
                    }
                }
            }
            Failed::Batch(_refused) => {
                self.solo = batch.len();
                put_back.extend(batch);
            }
        }
        for pending in put_back.into_iter().rev() {
            again.push_front(pending);
        }
        Ok(answers)
    }
}
