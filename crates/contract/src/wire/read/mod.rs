//! Is a signed read of one id.

pub mod body;
mod parsing;

use base::id::Uuid;
use trigger::claim::Received;

/// A signed read: what it reads and its claim, not yet proven.
#[derive(Debug)]
pub struct Read {
    /// The id read.
    pub(super) target: Uuid,
    /// The claim and its proof.
    pub(super) received: Received,
}

impl Read {
    /// The id read.
    #[must_use]
    pub const fn target(&self) -> Uuid {
        self.target
    }

    /// The claim and its proof.
    #[must_use]
    pub const fn received(&self) -> &Received {
        &self.received
    }
}
