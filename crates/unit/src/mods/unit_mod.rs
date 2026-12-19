//! A unit's mod of one version of a kind.

use crate::Pinned;
use crate::shelf::Body;

/// A unit's mod of one version of a kind: made only by `of`, never changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mod<B> {
    pub(super) kind: Pinned,
    pub(super) body: B,
}

impl<B: Body> Mod<B> {
    /// The name of the kind modified.
    #[must_use]
    pub fn kind(&self) -> &str {
        self.kind.name()
    }

    /// The version of the kind modified.
    #[must_use]
    pub const fn version(&self) -> i64 {
        self.kind.version()
    }

    /// The body the unit is held to.
    #[must_use]
    pub const fn body(&self) -> &B {
        &self.body
    }

    /// The class of the kind modified; an act declares it by its number (`Class::number`).
    #[must_use]
    pub const fn class(&self) -> crate::shelf::Class {
        B::CLASS
    }
}
