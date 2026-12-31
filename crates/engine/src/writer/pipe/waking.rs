//! Waiting for a batch to end or a command to come.

use super::in_flight::Pipe;
use super::ordered::Ordered;
use super::woken::Woken;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::sync::mpsc;

impl Pipe {
    /// Wait for a batch to end, and when `commands` is given, for a command too: whichever comes first. A report that has come is
    /// taken before a writer task's end is looked at, so a batch that was reported is never lost.
    pub(in crate::writer) async fn wake(&mut self, mut commands: Option<&mut mpsc::Receiver<crate::writer::Envelope>>) -> Woken {
        std::future::poll_fn(|cx| {
            match self.done.poll_recv(cx) {
                Poll::Ready(Some(done)) => return Poll::Ready(Woken::Done(done)),
                Poll::Ready(None) => return Poll::Ready(self.lost()),
                Poll::Pending => {}
            }
            if self.task_ended(cx) {
                return Poll::Ready(self.lost());
            }
            if let Some(inbox) = commands.as_deref_mut()
                && let Poll::Ready(next) = inbox.poll_recv(cx)
            {
                return Poll::Ready(Woken::Command(next));
            }
            Poll::Pending
        })
        .await
    }

    /// Whether a writer task has ended, each task still running set to wake `cx` when it does. A task ends on its own only when the
    /// pipe is gone (`work`), so one that ended while the pipe holds it crashed.
    fn task_ended(&mut self, cx: &mut Context<'_>) -> bool {
        self.tasks.iter_mut().any(|task| task.is_finished() || Pin::new(task).poll(cx).is_ready())
    }

    /// A writer task is lost with the batch it had, and the run ends with it: every batch after the run's first that has not committed
    /// is dropped (`Ordered::fail`), so no other task waits, holding a connection, for a batch that never commits.
    fn lost(&self) -> Woken {
        self.order.fail(self.run);
        Woken::Lost
    }
}

#[cfg(test)]
mod tests {
    use super::{Ordered, Pipe, Woken};
    use crate::writer::pipe::turn::Turn;
    use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
    use std::time::Duration;
    use support::failure::{Failure, same};

    /// A writer task that ends while the pipe holds it wakes the decider as lost, within the time given, and every batch after the
    /// run's first is dropped, so no task waits for the batch that is never reported. No connection is made: the pool is never asked.
    #[test]
    fn concurrent_a_lost_writer_task_wakes_the_decider_and_drops_the_batches_after_the_first() -> Result<(), Failure> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        runtime.block_on(async {
            let pool = PgPoolOptions::new().max_connections(2).connect_lazy_with(PgConnectOptions::new());
            let mut pipe = Pipe::new(&pool)?;
            pipe.tasks.first().ok_or(Failure::missing("writer task", &pipe.tasks))?.abort();
            match tokio::time::timeout(Duration::from_secs(5), pipe.wake(None)).await {
                Ok(Woken::Lost) => {}
                other => return Err(Failure::unequal("what wakes the decider within five seconds", &Woken::Lost, &other)),
            }
            let second = pipe.run.checked_add(1).ok_or(Failure::overflow("the run's second batch"))?;
            same("the turn of the batch after the lost run's first", &pipe.order.turn_now(second), &Turn::Dropped)
        })
    }
}
