//! Answering the batches that committed.

use super::ended::Ended;
use super::finished::Finished;
use super::in_flight::Pipe;
use crate::writer::{Heard, Pending};

impl Pipe {
    /// The commands of every batch in flight, in the order they were decided, taken out for a writer that stops: no answer of theirs
    /// comes from the pipe any more.
    pub(in crate::writer) fn unanswered(&mut self) -> Vec<Pending> {
        std::mem::take(&mut self.flight).into_values().flat_map(|batch| batch.commands).collect()
    }

    /// The answers of the batches at the front that committed, each command with its outcome, in order.
    pub(in crate::writer) fn release(&mut self, heard: &mut Vec<Heard>) {
        while self.flight.first_key_value().is_some_and(|(_id, batch)| match batch.finished {
            Ended::Finished(Finished::Committed) => true,
            Ended::Finished(Finished::Failed(_) | Finished::Dropped) | Ended::Flying => false,
        }) {
            if let Some((_id, batch)) = self.flight.pop_first() {
                heard.extend(batch.outcomes.into_iter().zip(batch.commands).map(|(outcome, Pending { command: _, arrival: _, answer })| Heard { outcome: Ok(outcome), answer }));
            }
        }
    }
}
