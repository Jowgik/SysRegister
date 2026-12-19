//! A writer task's report of a batch.

use super::finished::Finished;

/// A writer task's report of a batch.
#[derive(Debug)]
pub struct Done {
    pub(super) writer: usize,
    pub(super) id: u64,
    pub(super) finished: Finished,
}
