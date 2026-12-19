//! Where a page of nodes starts.

use base::id::Uuid;

/// Where a page of nodes, in the order of their ids, starts: at the first, or past the last node of the page before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AfterNode {
    /// The first node.
    First,
    /// The nodes whose id is past this one.
    Past(Uuid),
}
