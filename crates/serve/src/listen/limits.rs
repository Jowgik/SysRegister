//! The limits a listener's connections are held to.

use std::num::NonZeroUsize;
use std::time::Duration;

/// How long a connection is served and how long a listener waits, the same for every connection of one listener.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    pub(super) read: Duration,
    pub(super) idle: Duration,
    pub(super) pause: Duration,
}

impl Limits {
    /// The limits of an HTTP server of the engine's own (the front, the control plane, the portal). The idle time is longer than the 125
    /// seconds Cloudflare waits for an answer (ADR 0005, "The web address of a product").
    pub const SERVER: Self = Self { read: Duration::from_secs(20), idle: Duration::from_secs(130), pause: Duration::from_millis(100) };

    /// The open connections an HTTP server of the engine's own holds at most.
    pub const SERVER_MOST: NonZeroUsize = NonZeroUsize::MIN.saturating_add(2_047);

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
