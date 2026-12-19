//! The one detector of a stored nesting loop.

use crate::roster::Roster;
use base::id::Uuid;
use std::collections::BTreeSet;

impl Roster {
    /// The nodes among `candidates` that lie on a nesting loop: each node whose walk from it enters that node again. It is the
    /// one detector of a stored loop (`walk`), called by `Roster::from_latest` so no other loop check exists. `bound` is the
    /// count of the nodes, which a path cannot pass without entering one twice, so a walk here is never `WalkTooDeep`.
    // ponytail: one walk per node, O(n * (n + edges)) at load; index the parents once if a wall's node count makes it slow.
    pub(crate) fn loops(&self, candidates: &BTreeSet<Uuid>) -> BTreeSet<Uuid> {
        let bound = candidates.len();
        let mut looped = BTreeSet::new();
        for node in candidates {
            if self.walk(*node, bound).is_ok_and(|walk| walk.loops_at_start()) {
                let _new = looped.insert(*node);
            }
        }
        looped
    }
}
