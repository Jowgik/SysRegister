//! Is the portal's word on a second factor.

pub mod body;
pub mod covering;
mod hashing;
pub mod second;

use trigger::claim::Received;

/// The portal's word on a second factor: when it was passed, and the portal's proof of it, not yet proven.
#[derive(Debug)]
pub struct Factor {
    /// When the factor was passed, in microseconds.
    pub(super) at: i64,
    /// The portal's claim over the factor's hash, naming the platform wall.
    pub(super) received: Received,
}

impl Factor {
    /// When the factor was passed, in microseconds.
    #[must_use]
    pub const fn at(&self) -> i64 {
        self.at
    }

    /// The portal's claim over the factor's hash.
    #[must_use]
    pub const fn received(&self) -> &Received {
        &self.received
    }
}
