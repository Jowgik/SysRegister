//! One member of a node, as an aggregate reads it.

use super::keyed::keyed;
use base::fact::Fact;
use base::id::Uuid;
use std::collections::BTreeMap;

/// One member of a node as an aggregate reads it: its id, the kind and the state it is in, and its facts keyed by attribute.
#[derive(Debug, Clone)]
pub struct NodeMember<'a> {
    id: Uuid,
    pub(super) kind: &'a str,
    pub(super) state: &'a str,
    pub(super) facts: BTreeMap<Uuid, &'a Fact>,
}

impl<'a> NodeMember<'a> {
    /// A member of the kind `kind`, in the state `state`, holding `facts`.
    #[must_use]
    pub fn of(id: Uuid, kind: &'a str, state: &'a str, facts: &'a [Fact]) -> Self {
        Self { id, kind, state, facts: keyed(facts) }
    }

    /// The member's id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }
}
