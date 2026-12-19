//! How the batches in flight stand.

use super::ended::Ended;
use super::finished::Finished;
use super::flight::Flight;
use super::in_flight::Pipe;
use super::lead::Lead;
use super::settling::Settling;

impl Pipe {
    /// How many batches are in flight: sent and not yet answered.
    pub(in crate::writer) fn flying(&self) -> usize {
        self.flight.len()
    }

    /// Whether no batch is in flight.
    pub(in crate::writer) fn idle(&self) -> bool {
        self.flight.is_empty()
    }

    /// Whether every batch in flight has ended, or one still flies.
    pub(in crate::writer) fn settling(&self) -> Settling {
        if self.flight.values().any(|batch| match batch.finished {
            Ended::Finished(_) => false,
            Ended::Flying => true,
        }) {
            Settling::Flying
        } else {
            Settling::Settled
        }
    }

    /// Whether the first batch in flight has ended and did not commit, or the run goes on.
    pub(in crate::writer) fn lead(&self) -> Lead {
        match self.flight.values().next() {
            Some(Flight { finished: Ended::Finished(Finished::Failed(_) | Finished::Dropped), .. }) => Lead::Failed,
            Some(Flight { finished: Ended::Finished(Finished::Committed) | Ended::Flying, .. }) | None => Lead::Going,
        }
    }
}
