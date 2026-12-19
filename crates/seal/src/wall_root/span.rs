//! What a tree spans.

/// What a tree spans: nothing, or a level and an id that agrees with every id below it on the bits above that level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Span {
    /// An empty tree.
    Empty,
    /// The tree's level, and any id of it.
    Over {
        /// The level.
        level: u32,
        /// An id that agrees with every id below on the bits above the level.
        any: u128,
    },
}
