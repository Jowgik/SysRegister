//! What a leaf is the hash of.

/// What a leaf is the hash of: each unit, and the seal's tree and blocks, in a domain of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Domain {
    /// A version of a record unit.
    Record,
    /// A trigger unit.
    Trigger,
    /// An action unit.
    Action,
    /// A transaction unit.
    Transaction,
    /// A version of a node unit's state.
    Node,
    /// A leaf of the seal's Merkle tree (RFC 6962, section 2.1: the 0x00 prefix).
    TreeLeaf,
    /// A node of the seal's Merkle tree (RFC 6962, section 2.1: the 0x01 prefix).
    TreeNode,
    /// A block of the seal's chain.
    Block,
    /// A row of the store: the leaf a row's tag is made over (design.md E4).
    Row,
    /// A whole command: the hash an origin signs in its trigger (design.md E1; founder-rulings.md#trigger-and-action, "B is ok.").
    Command,
}
