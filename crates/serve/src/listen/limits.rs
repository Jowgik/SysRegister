//! The limits a listener's connections are held to.

use base::limits::{SERVER_ACCEPT_PAUSE, SERVER_CONNECTION_IDLE, SERVER_READ_DEADLINE};
use std::time::Duration;

/// How long a connection is served and how long a listener waits, the same for every connection of one listener.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    pub(super) read: Duration,
    pub(super) idle: Duration,
    pub(super) pause: Duration,
}

impl Limits {
    /// The limits of an HTTP server of the engine's own (the front, the control plane, the portal), each `base::limits`'.
    pub const SERVER: Self = Self { read: SERVER_READ_DEADLINE, idle: SERVER_CONNECTION_IDLE, pause: SERVER_ACCEPT_PAUSE };

    /// A client has `read` to send a request whole, a connection may carry nothing for `idle`, and a listener waits `pause` after an
    /// `accept` that failed.
    #[must_use]
    pub const fn new(read: Duration, idle: Duration, pause: Duration) -> Self {
        Self { read, idle, pause }
    }

    /// How long a request may take to be read whole.
    #[must_use]
    pub const fn read(&self) -> Duration {
        self.read
    }

    /// How long a connection may carry nothing.
    #[must_use]
    pub const fn idle(&self) -> Duration {
        self.idle
    }
}
