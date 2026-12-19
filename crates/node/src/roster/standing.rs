//! The last row of one member at one node.

use crate::change::Step;

/// Where one (node, member) stands: the sequence of its last row and that row's step, join or leave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    pub(super) sequence: i64,
    pub(super) step: Step,
}

impl Standing {
    /// The sequence of the last row.
    #[must_use]
    pub const fn sequence(&self) -> i64 {
        self.sequence
    }

    /// The step of the last row: join or leave.
    #[must_use]
    pub fn step(&self) -> Step {
        self.step.clone()
    }

}
