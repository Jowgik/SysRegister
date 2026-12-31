//! Whose facts an operand reads.

use crate::refusal::Refusal;

/// Whose facts an operand reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Holder {
    /// The unit the act changes.
    Unit,
    /// One member of a node the unit is in.
    Member,
    /// The node itself: a fact the node holds.
    Node,
    /// The other member of a pair of the node's members: the right side of a rule that holds for every two members.
    Peer,
}

base::numbered!(Holder, number, Refusal::HolderUnknown | SentHolderUnknown, Unit = 1, Member = 2, Node = 3, Peer = 4);
