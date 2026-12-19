//! How a batch ended.

use crate::refusal::Refusal;

/// How a batch ended.
#[derive(Debug)]
pub enum Finished {
    Committed,
    Failed(Refusal),
    /// Rolled back because a batch before it failed.
    Dropped,
}
