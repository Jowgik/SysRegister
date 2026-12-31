//! How often a thing is tried, and how long is waited between.

use std::time::Duration;

/// How many times a thing is tried at most, and how long is waited between two tries. Both are read from `crate::limits`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    tries: u32,
    wait: Duration,
}

impl Policy {
    /// At most `tries` tries, the first included, `wait` apart.
    #[must_use]
    pub const fn new(tries: u32, wait: Duration) -> Self {
        Self { tries, wait }
    }

    /// The most tries, the first included.
    #[must_use]
    pub const fn tries(&self) -> u32 {
        self.tries
    }

    /// The wait between two tries.
    #[must_use]
    pub const fn wait(&self) -> Duration {
        self.wait
    }
}
