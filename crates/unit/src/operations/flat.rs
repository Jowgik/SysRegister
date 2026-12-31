//! A call flattened.

use crate::operations::part::Part;
use action::operation::Operation as Primitive;
use std::collections::BTreeSet;

/// A call flattened to its parts, with the grants it needs and the operation kinds it reached: made only by `Chain::call`, so the parts
/// and the grants are always of one expansion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flat {
    pub(super) parts: Vec<Part>,
    pub(super) grants: BTreeSet<Primitive>,
    pub(super) nested: BTreeSet<String>,
}

impl Flat {
    /// The parts, in the order of the steps.
    #[must_use]
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// The parts, in the order of the steps, taken.
    #[must_use]
    pub fn into_parts(self) -> Vec<Part> {
        self.parts
    }

    /// Every grant the call needs, the called kind's own among them.
    #[must_use]
    pub const fn grants(&self) -> &BTreeSet<Primitive> {
        &self.grants
    }

    /// The operation kinds the call reached below the one called, by name: only those whose step ran.
    #[must_use]
    pub const fn nested(&self) -> &BTreeSet<String> {
        &self.nested
    }
}
