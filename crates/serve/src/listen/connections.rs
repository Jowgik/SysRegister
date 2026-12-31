//! The connections a listener took, each a task of its own, owned by the listener's loop until it ends.

use super::{Arrived, Listening};
use crate::error_stream::named;
use std::future::{Future, poll_fn};
use std::pin::pin;
use std::task::Poll;
use tokio::task::JoinSet;

/// The open connections of one listener. A task that is lost, by a panic, is named on the error stream when it ends; the others go on.
/// Dropped with the listener's loop, it ends every connection still open: a listener that is stopped leaves none served by no one.
#[derive(Debug)]
pub struct Connections {
    whose: String,
    tasks: JoinSet<()>,
}

impl Connections {
    /// No connection yet, of the listener named `whose` on the error stream.
    #[must_use]
    pub fn of(whose: String) -> Self {
        Self { whose, tasks: JoinSet::new() }
    }

    /// `connection` run as a task of its own.
    pub fn hold(&mut self, connection: impl Future<Output = ()> + Send + 'static) {
        let _handle = self.tasks.spawn(connection);
    }

    /// The next arrival on `listening`; the connections that end while it is waited for are taken in, and one that was lost is named on the
    /// error stream.
    pub async fn next(&mut self, listening: &Listening) -> Arrived {
        let Self { whose, tasks } = self;
        let mut arriving = pin!(listening.next());
        poll_fn(|context| {
            while let Poll::Ready(Some(ended)) = tasks.poll_join_next(context) {
                if let Err(lost) = ended {
                    // Non-fatal: the lost connection is closed to its own client, and the listener serves every other.
                    named(format_args!("{whose}: a connection's task was lost: {lost}"));
                }
            }
            arriving.as_mut().poll(context)
        })
        .await
    }
}
