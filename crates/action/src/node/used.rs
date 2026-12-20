//! The grants an act used.

use base::id::Uuid;
use std::collections::BTreeSet;

/// The grants an act used, as its act node records it: the grant node of each operation the act called, in ascending id order,
/// or none for an act the gate withheld. An act that calls one operation uses one grant; a mixed act uses the grant of every
/// operation it calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Used {
    /// The act used the grant at these nodes, in ascending order: one per operation called.
    Grants(BTreeSet<Uuid>),
    /// The gate withheld the act: it used no grant.
    Nothing,
}

impl Used {
    /// The grants the act used, in ascending order; empty for an act the gate withheld.
    #[must_use]
    pub fn nodes(&self) -> Vec<Uuid> {
        match self {
            Self::Grants(grants) => grants.iter().copied().collect(),
            Self::Nothing => Vec::new(),
        }
    }

    /// The used grants of one grant node: a single grant's set.
    #[must_use]
    pub fn of(grant: Uuid) -> Self {
        Self::Grants(BTreeSet::from([grant]))
    }
}
