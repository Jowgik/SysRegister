//! An act's call as the wall's held kind expands it.

use action::operation::Operation;
use std::collections::BTreeSet;
use unit::operations::{Flat, Operation as Kind, Part};

/// An act's call of a developer's operation kind as the wall's held kind expands it (docs/design.md 4.1 and 4.5): the grant the
/// kind names, which the act's trigger is signed under, and the primitives of its expansion. The act is one operation, the kind's own;
/// the further grants a call that varies needs are `Content::needed`'s. Its content must
/// be the kind's expansion, no primitive more and none less, or it calls none (`OperationNotOne`). Made only from a held kind
/// (`Naming::resolve`), never from one a caller hands in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Calling {
    pub(super) grant: Operation,
    pub(super) steps: BTreeSet<Operation>,
}

impl Calling {
    /// The call of `kind` that expands to `flat`: the primitives are those of this call's parts, so a step not run is not expected.
    #[must_use]
    pub(super) fn of(kind: &Kind, flat: &Flat) -> Self {
        Self { grant: kind.grant(), steps: flat.parts().iter().map(Part::primitive).collect() }
    }
}
