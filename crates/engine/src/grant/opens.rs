//! What a read grant opens by its scope.

use crate::grant::clause::Clause;
use crate::grant::scope::Clauses;
use base::id::Uuid;
use std::collections::BTreeSet;

/// What a read grant opens, as its scope reads (`Clauses::opens`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opens {
    /// Every attribute the wall declares, now and later, over the whole wall: a scope within no clause.
    Every,
    /// The attributes its `Fields` clauses name, over the units the agent owns or holds authority over.
    Named(BTreeSet<Uuid>),
}

impl Clauses {
    /// What a read grant within this scope opens: the one reading of a read grant's scope (ADR 0009: "Read rights are grants of the
    /// same shape naming a read"), read by `ReadGrant::scoped` for a grant held and by `Created::within` for a grant given. Within no
    /// clause, every attribute the wall declares, now and later; within clauses, the attributes its `Fields` clauses name.
    #[must_use]
    pub fn opens(&self) -> Opens {
        match self {
            Self::Open => Opens::Every,
            Self::Limited { .. } => {
                let mut attributes: BTreeSet<Uuid> = BTreeSet::new();
                for clause in self.clauses() {
                    match clause {
                        Clause::Fields(named) => attributes.extend(named.iter().copied()),
                        Clause::Kind(_) | Clause::Holds(_) | Clause::Moves { .. } => {}
                    }
                }
                Opens::Named(attributes)
            }
        }
    }
}
