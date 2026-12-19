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
        self.next = id.checked_add(1).ok_or(Refusal::WriterCrashed)?;
        let sheet = Arc::new(sheet);
        let mut after = Waits::Nothing;
        let mut marked = Marked::Unread;
        if !self.flight.is_empty() {
            let own = sheet.marks(&self.references)?;
            for batch in self.flight.values_mut() {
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
            marked = Marked::Read(own);
        }
        let _new = self.flight.insert(id, Flight { id, commands, outcomes, snap, sheet: Arc::clone(&sheet), marks: marked, finished: Ended::Flying });
        let job = Job { id, after, sheet, order: Arc::clone(&self.order) };
        self.asks.get(writer).ok_or(Refusal::WriterCrashed)?.send(job).await.map_err(|_closed| Refusal::WriterCrashed)
    }
}
