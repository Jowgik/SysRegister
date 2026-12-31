//! Names what a personal value is a fact of, whatever transaction stated it.

use crate::keys::identity::ValueId;
use base::id::Uuid;

/// The holder of a personal value and its attribute: what an erasure names, across every transaction that stated the fact.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Owner {
    holder: Uuid,
    attribute: Uuid,
}

impl Owner {
    /// The fact `attribute` of `holder`: a unit, a node, or the wall for an act's own trigger, action or transaction.
    #[must_use]
    pub const fn of(holder: Uuid, attribute: Uuid) -> Self {
        Self { holder, attribute }
    }

    /// The unit, node or wall that holds the fact.
    #[must_use]
    pub const fn holder(&self) -> Uuid {
        self.holder
    }

    /// The fact's attribute.
    #[must_use]
    pub const fn attribute(&self) -> Uuid {
        self.attribute
    }
}

impl ValueId {
    /// What the value is a fact of.
    #[must_use]
    pub const fn owner(&self) -> Owner {
        Owner::of(self.holder(), self.attribute())
    }
}
