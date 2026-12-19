//! The first batch of a run that failed.

use super::turn::Turn;

/// The first batch of a run that failed, or that none has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// No batch of the run has failed.
    None,
    /// This batch, the first of the run to fail.
    At(u64),
}

impl Failure {
    /// What the failure means for batch `id`: dropped when a batch before it failed.
    pub(super) const fn turn(&self, id: u64) -> Turn {
        match self {
            Self::At(first) if *first < id => Turn::Dropped,
            Self::At(_) | Self::None => Turn::Mine,
        }
    }
}
