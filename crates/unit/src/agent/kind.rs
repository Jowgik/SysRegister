//! What an agent kind is.

use crate::access::Access;
use crate::records::sealed::Faceted;
use crate::records::{Facets, Sensitivity, Stateful};
use crate::refusal::Refusal;
use crate::shelf::Startable;
use base::id::Uuid;
use record::value::Sides;

/// The kind of every actor that signs an act: its facets and how its units may be changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    pub(super) facets: Facets,
    /// Whether a primitive act may change its units or an operation alone may (design.md 4.4); stated with the kind, never assumed.
    pub(super) access: Access,
}

impl Faceted for Agent {
    fn facets(&self) -> &Facets {
        &self.facets
    }

    fn facets_mut(&mut self) -> &mut Facets {
        &mut self.facets
    }
}

impl Stateful for Agent {}

impl crate::records::Describes for Agent {
    fn described(&self) -> &std::collections::BTreeMap<base::id::Uuid, crate::records::Sensitivity> {
        self.facets.described()
    }
}

impl Agent {
    /// An agent kind whose state is stated by `state`, marked `mark`, and starts as `first`, with no other fact yet and no step.
    /// `access` says whether its units may be changed by a primitive act (open) or only through an operation (closed): every kind
    /// states one, so no agent kind is made without it.
    ///
    /// # Errors
    /// The abstract unit's refusal of the state's name.
    pub fn new(state: Uuid, first: &str, mark: Sensitivity, access: Access) -> Result<Self, Refusal> {
        Ok(Self { facets: Facets::new(state, first, mark)?, access })
    }

    /// Whether the agent kind's units may be changed by a primitive act or only through an operation.
    #[must_use]
    pub fn access(&self) -> Access {
        self.access.clone()
    }
}

impl Startable for Agent {
    /// An agent declares no measure, so a unit of it owes nothing and holds nothing: both sides refused, as the engine reads an
    /// agent's sides everywhere.
    fn start_sides(&self) -> Sides {
        Sides::closed()
    }
}
