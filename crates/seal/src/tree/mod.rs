//! The Merkle tree of one table of one commit (RFC 6962, section 2.1; founder-rulings.md#hash-and-seal: "a Merkle root
//! per table"). A leaf hash is `Leaf::of(Domain::TreeLeaf, [leaf])` and a node is `Leaf::of(Domain::TreeNode, [left,
//! right])`: the one formula of `base::leaf`, with the 0x00 and 0x01 prefixes of the RFC as the two domains. The shape is
//! the RFC's for any count, one included: the left subtree is the largest power of two below the count. Building it
//! level by level, pairing neighbours and carrying an unpaired last node up unchanged, gives that shape.
//!
//! An inclusion proof is the RFC's audit path (section 2.1.1), bottom up, and `Proof::verify` is the RFC 9162 walk
//! (section 2.1.3.2) that checks it against a root by index and size alone.

mod hashes;
pub mod levels;
pub mod proof;
mod proof_bytes;
mod proof_of;
mod root_of;
pub mod verify;

pub use levels::Tree;
pub use proof::Proof;
