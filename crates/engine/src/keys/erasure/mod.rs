//! Is an erasure as a caller asks it.

pub mod sensitive;

use base::id::Uuid;
use std::collections::BTreeSet;

/// An erasure as a caller asks it (ADR 0012): the unit and the facts whose values' keys the key service is to destroy. It names at
/// least one fact by its shape (`of` takes the first apart from the rest), so an erasure of nothing cannot be made. The writer holds
/// it to the facts its kinds in force mark sensitive (`Erasure::sensitive`) before any key is touched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Erasure {
    unit: Uuid,
    /// The fact named first, kept apart so the stored and hashed erasure names it first, as the caller did (`first_and_rest`).
    first: Uuid,
    facts: BTreeSet<Uuid>,
}

/// The facts an erasure names, as it is hashed and stored (`Erasure::first_and_rest`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstAndRest {
    /// The fact named first.
    pub(crate) first: Uuid,
    /// The others, each once, in the facts' order.
    pub(crate) rest: Vec<Uuid>,
}

impl Erasure {
    /// The erasure of the facts `first` and `more` of `unit`.
    #[must_use]
    pub fn of(unit: Uuid, first: Uuid, more: impl IntoIterator<Item = Uuid>) -> Self {
        let mut facts: BTreeSet<Uuid> = more.into_iter().collect();
        let _new = facts.insert(first);
        Self { unit, first, facts }
    }

    /// The fact named first and the others, each once, in the facts' order: the one shape an erasure is hashed and stored in
    /// (ADR 0012 step 2), so a stored erasure names at least one fact, as a made one does.
    pub(crate) fn first_and_rest(&self) -> FirstAndRest {
        FirstAndRest { first: self.first, rest: self.facts.iter().copied().filter(|fact| *fact != self.first).collect() }
    }

    /// The unit the erased facts are of.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// The facts named, each once.
    #[must_use]
    pub const fn facts(&self) -> &BTreeSet<Uuid> {
        &self.facts
    }
}
