//! Putting a batch in flight.

use super::ended::Ended;
use super::flight::Flight;
use super::in_flight::Pipe;
use super::job::Job;
use super::marked::Marked;
use super::waits::Waits;
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::sheet::Sheet;
use crate::writer::{Pending, Snap};
use std::sync::Arc;

impl Pipe {
    /// Send `sheet`, the batch of `commands` whose outcomes are `outcomes`, on the connection of `writer`. It waits for the earlier
    /// batches in flight whose rows it holds a reference to.
    ///
    /// # Errors
    /// The refusal of reading the sheet's references; `WriterCrashed` when the writer's task is gone.
    pub(in crate::writer) async fn send(&mut self, writer: usize, commands: Vec<Pending>, outcomes: Vec<Outcome>, snap: Snap, sheet: Sheet) -> Result<(), Refusal> {
        let id = self.next;
        let sheet = Arc::new(sheet);
        // In flight before anything can fail, so a writer that stops here still holds the callers to tell (`Pipe::unanswered`).
        let _new = self.flight.insert(id, Flight { id, commands, outcomes, snap, sheet: Arc::clone(&sheet), marks: Marked::Unread, finished: Ended::Flying });
        self.next = id.checked_add(1).ok_or(Refusal::WriterCrashed)?;
        let mut after = Waits::Nothing;
        if self.flight.len() > 1 {
            let own = sheet.marks(&self.references)?;
            for batch in self.flight.range_mut(..id).map(|(_id, batch)| batch) {
                let needed = match &batch.marks {
                    Marked::Read(marks) => own.needs(marks),
                    Marked::Unread => {
                        let marks = batch.sheet.marks(&self.references)?;
                        let needed = own.needs(&marks);
                        batch.marks = Marked::Read(marks);
                        needed
                    }
                };
                if needed {
                    after = after.and(batch.id);
                }
            }
            if let Some(sent) = self.flight.get_mut(&id) {
                sent.marks = Marked::Read(own);
            }
        }
        let job = Job { id, after, sheet, order: Arc::clone(&self.order) };
        self.asks.get(writer).ok_or(Refusal::WriterCrashed)?.send(job).await.map_err(|_closed| Refusal::WriterCrashed)
    }
}
