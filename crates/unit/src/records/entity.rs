//! What an entity kind is.

use crate::access::Access;
use crate::links::Links;
use crate::records::describes::Describes;
use crate::records::facets::Facets;
use crate::records::sealed;
use crate::records::sensitivity::Sensitivity;
use crate::records::stateful::Stateful;
use crate::records::valued::Valued;
use crate::refusal::Refusal;
use crate::shelf::Startable;
use base::id::Uuid;
use record::value::Sides;
use std::collections::BTreeMap;

impl Describes for Entity {
    fn described(&self) -> &BTreeMap<Uuid, Sensitivity> {
        self.facets.described()
    }
}

/// A unit with facts and a state, and the value it may hold when it declares measures: its facets, how its units may be changed
/// and, when it declares them, its measures with its two sides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entity {
    pub(super) facets: Facets,
    /// The measures it may hold value in and the two sides it declares, stated together or not at all.
    pub(super) value: Valued,
    /// Whether a primitive act may change its units or an operation alone may (design.md 4.4); stated with the kind, never assumed.
    pub(super) access: Access,
}

impl sealed::Faceted for Entity {
    fn facets(&self) -> &Facets {
        &self.facets
    }

    fn facets_mut(&mut self) -> &mut Facets {
        &mut self.facets
    }
}

impl Stateful for Entity {}

impl Entity {
    /// An entity whose state is stated by `state`, marked `mark`, and starts as `first`, with no other fact yet, no step and no
    /// measure declared. `access` says whether its units may be changed by a primitive act (open) or only through an operation
    /// (closed): every kind states one, so no entity is made without it.
    ///
    /// # Errors
    /// The abstract unit's refusal of the state's name.
    pub fn new(state: Uuid, first: &str, mark: Sensitivity, access: Access) -> Result<Self, Refusal> {
        Ok(Self { facets: Facets::new(state, first, mark)?, value: Valued::Undeclared, access })
    }

    /// The links the entity declares.
    #[must_use]
    pub const fn links(&self) -> &Links {
        &self.facets.links
    }

    /// Whether the entity's units may be changed by a primitive act or only through an operation.
    #[must_use]
    pub fn access(&self) -> Access {
        self.access.clone()
    }

    /// Whether `measure` is one the entity may hold value in: a keyed read of its measures.
    #[must_use]
    pub fn measured(&self, measure: Uuid) -> bool {
        match &self.value {
            Valued::Declared { measures, .. } => measures.contains(&measure),
            Valued::Undeclared => false,
        }
    }

    /// Whether the entity declares value, and with it its measures and sides.
    #[must_use]
    pub const fn value(&self) -> &Valued {
        &self.value
    }

    /// The two sides a unit of the kind declares at its start (`Valued::sides`).
    #[must_use]
    pub fn sides(&self) -> Sides {
        self.value.sides()
    }
}

impl Startable for Entity {
    fn start_sides(&self) -> Sides {
        self.sides()
    }
}
