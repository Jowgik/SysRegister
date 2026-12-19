//! How far a run of batches has come.

use super::failure::Failure;
use crate::refusal::Refusal;
use std::sync::Arc;
use tokio::sync::watch;

/// How far a run of batches has come: the number of the last batch committed and the first batch that failed.
#[derive(Debug, Clone)]
pub struct Progress {
    pub(super) committed: u64,
    pub(super) failed: Failure,
}

impl Progress {
    /// The order a run of batches commits in, shared by the writer tasks that send them. A run begins at batch `first`, the next id
    /// the pipe gives, and ends when a batch fails and the decider has read the wall again: ids rise across runs, so a batch of one
    /// run never holds the id of a batch of another, and the run counts as committed every batch before its first.
    ///
    /// # Errors
    /// `WriterCrashed` for a first batch of 0, which no pipe gives.
    pub(super) fn begin(first: u64) -> Result<Arc<watch::Sender<Self>>, Refusal> {
        let committed = first.checked_sub(1).ok_or(Refusal::WriterCrashed)?;
        Ok(Arc::new(watch::channel(Self { committed, failed: Failure::None }).0))
    }
}
