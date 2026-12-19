//! A kind at one of its versions.

use crate::Pinned;
use crate::shelf::body::Body;
use crate::shelf::class::Class;

/// A kind at one of its versions: its name, its version and its body. Made only by `Shelf::declared` or `Shelf::restored`,
/// its fields private, and never changed: a new version is a new `Version`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version<B> {
    pub(super) pinned: Pinned,
    pub(super) body: B,
}

impl<B: Body> Version<B> {
    /// The kind's name.
    #[must_use]
    pub fn name(&self) -> &str {
        self.pinned.name()
    }

    /// The kind's version.
    #[must_use]
    pub const fn version(&self) -> i64 {
        self.pinned.version()
    }

    /// The kind's name and version together.
    #[must_use]
    pub const fn pinned(&self) -> &Pinned {
        &self.pinned
    }

    /// The kind's body.
    #[must_use]
    pub const fn body(&self) -> &B {
        &self.body
    }

    /// The class of the kind; an act declares it by its number (`Class::number`).
    #[must_use]
    pub const fn class(&self) -> Class {
        B::CLASS
    }
}
