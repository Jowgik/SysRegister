//! Whether the wall holds a grant node.

/// Whether the wall holds a grant node: none before its founding act, at least one from it on, read from the writer's memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrantNodes {
    /// The wall holds no grant node: only a founding act may act on it.
    Absent,
    /// The wall holds a grant node: its founding act applied.
    Present,
}
