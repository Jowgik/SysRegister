//! The one detector of a stored nesting loop.

use crate::refusal::Refusal;
use crate::roster::Roster;
use base::id::Uuid;
use std::collections::BTreeSet;

impl Roster {
    /// The nodes among `candidates` that lie on a nesting loop: each node whose walk from it enters that node again. It is the
    /// one detector of a stored loop (`walk`), called by `Roster::from_latest` so no other loop check exists. `bound` is the
    /// count of `candidates`: when they name every node of the roster, a path cannot pass it without entering a node twice.
    ///
    /// # Errors
    /// `WalkTooDeep` when `candidates` leaves out a node and a walk passes `bound`: a node whose walk is cut is never told as on
    /// no loop.
    // ponytail: one walk per node, O(n * (n + edges)) at load; index the parents once if a wall's node count makes it slow.
    pub(crate) fn loops(&self, candidates: &BTreeSet<Uuid>) -> Result<BTreeSet<Uuid>, Refusal> {
        let bound = candidates.len();
        let mut looped = BTreeSet::new();
        for node in candidates {
            if self.walk(*node, bound)?.loops_at_start() {
                let _new = looped.insert(*node);
            }
        }
        Ok(looped)
    }
}
