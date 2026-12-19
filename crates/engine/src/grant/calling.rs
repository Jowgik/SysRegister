//! An act's call as the wall's held kind expands it.

use action::operation::Operation;
use std::collections::BTreeSet;
use unit::operations::Operation as Kind;

/// An act's call of a developer's operation kind as the wall's held kind expands it (docs/design.md 4.1 and 4.5): the one grant
/// the kind needs and the primitives of its expansion. The act is one operation with one grant, the kind's own; its content must
/// be the kind's expansion, no primitive more and none less, or it calls none (`OperationNotOne`). Made only from a held kind
/// (`Naming::resolve`), never from one a caller hands in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Calling {
    pub(super) grant: Operation,
    pub(super) steps: BTreeSet<Operation>,
}

impl Calling {
    /// The call of `kind`.
    #[must_use]
    pub(super) fn of(kind: &Kind) -> Self {
        Self { grant: kind.grant(), steps: kind.steps().iter().map(|step| step.operation()).collect() }
    }
}
