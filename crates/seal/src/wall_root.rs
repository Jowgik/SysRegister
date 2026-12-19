//! The wall's root over its loose units (design.md 4.6: "a unit's hash is its version chain ... the wall's over its modules
//! and loose units"; founder-rulings.md#hash-and-seal, 2026-11-13). At the atoms there are no blocks and no modules, so the
//! wall's root is the root of one Merkle tree over the current hashes of the wall's units. The tree holds a node only where
//! the paths of its units branch (Decided 2026-11-14a): over the 128 bits of the ids, highest bit first, a branch stands at
//! the level where the ids below it first part, and a unit's leaf stands where it is alone. The shape is the one the set of
//! ids gives, so the root depends on which units hold which hashes and never on the order they were changed in. A leaf
//! hashes its unit's id with its hash, so a leaf binds its place wherever it stands; a branch hashes its level with its two
//! children. Leaf and node hashes are the tree's two domains of `base::leaf`, the 0x00 and 0x01 prefixes of RFC 6962,
//! section 2.1. A wall with no unit has the hash of one empty leaf as its root.
//!
//! The writer keeps the tree in memory. The units every act of a batch changed (`Batch`, each act's joined by `Batch::then`)
//! are applied in one call at the batch's commit (`WallRoot::apply`): each branch above a changed leaf is recomputed once,
//! and the call gives back the nodes that changed (`Applied`), which the engine persists once for the batch: a changed leaf
//! at level 0 under its unit's id, a branch at its level under the ids' bits above it.

pub mod applied;
mod apply;
pub mod batch;
pub mod changed;
mod grown;
mod hashes;
pub mod path_node;
mod placement;
pub mod root;
pub mod side;
pub mod span;
pub mod tree;

pub use applied::Applied;
pub use batch::Batch;
pub use changed::{Changed, Given};
pub use path_node::Node;
pub use root::WallRoot;
pub use side::Side;
pub use span::Span;
pub use tree::Tree;
