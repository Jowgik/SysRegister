//! What stands when a request is decided.

use crate::member::Member;
use base::id::Uuid;
use std::collections::BTreeSet;

/// What the engine read to decide a request: the nodes and members of the wall the request names that exist (units the
/// act starts included), the nodes that are an act's, and the roster of the memberships the request touches. The ids of the
/// nodes the request begins are looked for among the nodes, the acts' nodes and the units, so one found is held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub(super) nodes: BTreeSet<Uuid>,
    pub(super) members: BTreeSet<Member>,
    pub(super) acts: BTreeSet<Uuid>,
}

impl Found {
    /// What stands.
    #[must_use]
    pub const fn of(nodes: BTreeSet<Uuid>, members: BTreeSet<Member>, acts: BTreeSet<Uuid>) -> Self {
        Self { nodes, members, acts }
    }
}
