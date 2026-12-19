//! The attempts table of a wall as the audit reads it.

use crate::attempts::row::AttemptRow;
use base::mark::Read;

/// The attempts table of a wall as the audit reads it: the rows whose tag holds, and the rows whose tag fails, each named
/// (design.md E4). No decision reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Audited {
    pub(super) held: Vec<AttemptRow<Read>>,
    pub(super) failing: Vec<AttemptRow<Read>>,
}

impl Audited {
    /// The rows whose tag holds.
    #[must_use]
    pub fn held(&self) -> &[AttemptRow<Read>] {
        &self.held
    }

    /// The rows whose tag fails.
    #[must_use]
    pub fn failing(&self) -> &[AttemptRow<Read>] {
        &self.failing
    }
}
