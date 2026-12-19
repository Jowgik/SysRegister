//! The runs of numbers a membership row can break.

/// Which run of numbers a membership row breaks (docs/design.md, section 3: a sequence per (node, member), the node's place
/// and its count after).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Run {
    /// The sequence of a (node, member) is not the one after the last row's.
    Sequence,
    /// The place in a node is not the one after the last row's.
    Place,
    /// The node's count after the row is not the last row's count moved by the row's step.
    CountAfter,
}
