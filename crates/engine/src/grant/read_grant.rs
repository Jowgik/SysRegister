//! One read grant an agent holds.

use crate::grant::opens::Opens;
use crate::grant::reach::Reach;
use crate::grant::scope::Clauses;
use base::id::Uuid;
use std::collections::BTreeSet;

/// One read grant: the grant node it is, the attributes of unit facts it opens and how far it reaches. A grant node's members
/// hold it while they are members, as they hold a write grant. Its facts are the record unit's, read from the writer's memory; no
/// caller hands one to the gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadGrant {
    node: Uuid,
    pub(super) attributes: Vec<Uuid>,
    pub(super) reach: Reach,
}

impl ReadGrant {
    /// The read grant at `node`, opening `attributes` over `reach`.
    #[must_use]
    pub const fn of(node: Uuid, attributes: Vec<Uuid>, reach: Reach) -> Self {
        Self { node, attributes, reach }
    }

    /// The read grant at `node` that `scope` opens, `declared` being every attribute the wall's kinds name: the one reading of a read
    /// grant's scope, for a grant the founding act began and for one an act creates after it alike (ADR 0009: "Read rights are grants
    /// of the same shape naming a read"). Within no clause it opens every declared attribute over the whole wall (the founding act's
    /// first agent's root read); within clauses it opens the attributes its `Fields` clauses name, over the units the agent owns or
    /// holds authority over (`Reach::Units`).
    #[must_use]
    pub fn scoped(node: Uuid, scope: &Clauses, declared: &BTreeSet<Uuid>) -> Self {
        match scope.opens() {
            Opens::Every => Self::of(node, declared.iter().copied().collect(), Reach::Wall),
            Opens::Named(attributes) => Self::of(node, attributes.into_iter().collect(), Reach::Units),
        }
    }

    /// The grant node it is.
    #[must_use]
    pub const fn node(&self) -> Uuid {
        self.node
    }

    /// The attributes it opens.
    #[must_use]
    pub fn attributes(&self) -> &[Uuid] {
        &self.attributes
    }

    /// How far it reaches.
    #[must_use]
    pub fn reach(&self) -> Reach {
        self.reach.clone()
    }
}
