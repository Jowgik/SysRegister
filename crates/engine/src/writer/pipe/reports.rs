//! Noting the batches that ended.

use super::done::Done;
use super::ended::Ended;
use super::in_flight::Pipe;
use crate::refusal::Refusal;

impl Pipe {
    /// Note that a batch ended.
    ///
    /// # Errors
    /// `WriterCrashed` for a report of a batch of the run going on that is not in flight: no such batch was sent.
    pub(in crate::writer) fn settle(&mut self, done: Done) -> Result<(), Refusal> {
        let _was_taken = self.free.insert(done.writer);
        match self.flight.get_mut(&done.id) {
            Some(batch) => batch.finished = Ended::Finished(done.finished),
            // A report of a batch of a run already ended (`end_run`): ids rise across runs, so no batch of a later run holds its id,
            // and nothing of that run is waited for.
            None if done.id < self.run => {}
            None => return Err(Refusal::WriterCrashed),
        }
        Ok(())
    }

    /// Note every batch that has ended already.
    ///
    /// # Errors
    /// As `settle`.
    pub(in crate::writer) fn collect(&mut self) -> Result<(), Refusal> {
        while let Ok(done) = self.done.try_recv() {
            self.settle(done)?;
        }
        Ok(())
    }
}
