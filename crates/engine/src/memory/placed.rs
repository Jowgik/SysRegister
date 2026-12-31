//! Says what a unit or a node is counted as.

/// What a unit or a node is counted as, in each count that holds it: the kind it is pinned to and the state its stored rows give.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Placed {
    /// Pinned to a kind, in a state.
    At {
        /// The name of the kind.
        kind: String,
        /// The state.
        state: String,
    },
    /// The stored rows give no state in the clear: a sealed state, which only the engine's opening reads (design.md section 10), a state
    /// not stated, a grant node, or a unit the act now absorbed starts, whose rows are kept after it (`Memory::count_act`).
    Unread,
}
