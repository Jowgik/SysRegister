//! Whether a batch in flight has ended.

use super::finished::Finished;

/// Whether a batch in flight has ended.
#[derive(Debug)]
pub enum Ended {
    /// Its writer task has not reported it.
    Flying,
    /// It ended so.
    Finished(Finished),
}
