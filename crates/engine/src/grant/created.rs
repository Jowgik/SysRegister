//! A grant an act gives after founding.

use crate::grant::scope::Clauses;
use action::operation::Operation;

/// A grant an act gives after founding, one it creates or one that stands on a grant node already created: the operation of its grant
/// node and the scope it is within, as the node is stored. Every pair is a grant: a read grant's scope is what it opens
/// (`Clauses::opens`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Created {
    pub(super) operation: Operation,
    pub(super) scope: Clauses,
}

impl Created {
    /// The grant of `operation` within `scope`.
    #[must_use]
    pub const fn of(operation: Operation, scope: Clauses) -> Self {
        Self { operation, scope }
    }
}
