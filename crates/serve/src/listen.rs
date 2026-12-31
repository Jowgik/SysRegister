//! The one place a program of the engine accepts connections (founder, 2026-12-03: "did you just patch instead of root fix?"; ADR 0005,
//! ADR 0004). The front, the control plane, the portal and the host's gates and order door each took connections in a loop of their own,
//! and each had the same three faults: a client that sent nothing held a connection for ever, nothing counted the open ones, and one
//! failed `accept` ended the program. A listener is now served only as a `Listening`, which is made from its limits: a request is read
//! within a deadline, the open connections are counted against every cap they fall under, and a failed `accept` is told and waited out.
//!
//! Two kinds of server use it. The gates and the order door read their own bytes and take the connections from `Listening::next`. The HTTP
//! servers hand `serve` the function that answers one request, and get each request with its body already read.

pub mod arrived;
mod busy;
mod connection;
pub mod connections;
pub mod counts;
pub mod limits;
pub mod place;
mod serve;
pub mod taking;
mod turned_away;
pub mod unread;
pub mod unserved;
mod whole;

pub use arrived::Arrived;
pub use busy::busy;
pub use connections::Connections;
pub use counts::Counts;
pub use limits::Limits;
pub use place::Place;
pub use serve::{serve, serve_late};
pub use turned_away::turned_away;
pub use unread::Unread;
pub use unserved::Unserved;
pub(crate) use whole::whole;

use crate::error_stream::named;
use tokio::net::TcpListener;
use tokio::sync::TryAcquireError;

/// A listener with its limits and its counts: the only thing connections are taken from.
#[derive(Debug)]
pub struct Listening {
    listener: TcpListener,
    whose: String,
    limits: Limits,
    counts: Counts,
}

impl Listening {
    /// `listener`, named `whose` in the log, under `limits`, its open connections counted in `counts`.
    #[must_use]
    pub const fn new(listener: TcpListener, whose: String, limits: Limits, counts: Counts) -> Self {
        Self { listener, whose, limits, counts }
    }

    /// `listener` under the limits of an HTTP server of the engine's own.
    #[must_use]
    pub fn server(listener: TcpListener, whose: &str) -> Self {
        Self::new(listener, whose.to_owned(), Limits::SERVER, Counts::server())
    }

    /// The listener's limits.
    #[must_use]
    pub fn limits(&self) -> Limits {
        self.limits.clone()
    }

    /// The next connection. An `accept` that fails (no file descriptor left, a connection reset before it was taken) is written to the
    /// error stream and waited out for the pause, and the listener is asked again: it is never the end of a listener.
    pub async fn next(&self) -> Arrived {
        loop {
            match self.listener.accept().await {
                Ok((stream, _peer)) => {
                    return match self.counts.place() {
                        Ok(place) => Arrived::Admitted(stream, place),
                        Err(TryAcquireError::NoPermits | TryAcquireError::Closed) => Arrived::Full(stream),
                    };
                }
                Err(failed) => {
                    // Non-fatal: no connection was taken, so no client waits on an answer; the listener stands and is asked again.
                    named(format_args!("{}: accept failed: {:?}", self.whose, failed.kind()));
                    tokio::time::sleep(self.limits.pause).await;
                }
            }
        }
    }
}
