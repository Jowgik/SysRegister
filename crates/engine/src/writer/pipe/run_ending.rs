//! Ending a run of batches.

use super::flight::Flight;
use super::in_flight::Pipe;
use super::progress::Progress;
use crate::refusal::Refusal;
use std::collections::BTreeMap;

impl Pipe {
    /// Every batch in flight, taken out, and a new run begun at the next id: nothing of the run that ended is waited for, and no
    /// batch of the new run takes the id of one of it.
    ///
    /// # Errors
    /// `WriterCrashed` of `Progress::begin`.
    pub(in crate::writer) fn end_run(&mut self) -> Result<BTreeMap<u64, Flight>, Refusal> {
        self.order = Progress::begin(self.next)?;
        self.run = self.next;
        Ok(std::mem::take(&mut self.flight))
    }
}
