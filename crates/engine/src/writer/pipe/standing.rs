//! How the batches in flight stand.

use super::ended::Ended;
use super::finished::Finished;
use super::flight::Flight;
use super::in_flight::Pipe;
use super::lead::Lead;
use super::settling::Settling;
use base::limits::WALL_BATCHES_IN_FLIGHT;

impl Pipe {
    /// Whether the pipe takes a batch now: fewer than `WALL_BATCHES_IN_FLIGHT` are in flight and a connection is free to send it on. A
    /// pool may hold fewer connections than batches may fly (the front's sandbox pool holds 2), so both are asked, here and nowhere else;
    /// while the pipe takes none, the commands wait and go together in the next batch.
    pub(in crate::writer) fn takes(&self) -> bool {
        self.flight.len() < WALL_BATCHES_IN_FLIGHT && !self.free.is_empty()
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

#[cfg(test)]
mod tests {
    use super::Pipe;
    use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
    use support::failure::{Failure, same};

    /// A pipe over a pool of two connections takes two batches and no third, and takes one again once a connection is given back. No
    /// connection is made: the pool is never asked.
    #[test]
    fn concurrent_a_pipe_takes_no_more_batches_than_its_pool_has_connections() -> Result<(), Failure> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        runtime.block_on(async {
            let mut pipe = Pipe::new(&PgPoolOptions::new().max_connections(2).connect_lazy_with(PgConnectOptions::new()))?;
            let first = pipe.reserve()?;
            same("a pipe with one of two connections taken", &pipe.takes(), &true)?;
            let _second = pipe.reserve()?;
            same("a pipe with both connections taken", &pipe.takes(), &false)?;
            pipe.give_back(first);
            same("a pipe with a connection given back", &pipe.takes(), &true)
        })
    }
}
