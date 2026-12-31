//! The seal (founder-rulings.md#hash-and-seal: "I want to create an unbroken chain of hashes,
//! similar to blockchain"). With one writer per wall (founder-rulings.md#transaction), the writer chains each commit
//! itself: one block holds the wall, the commit's number in that wall (from 1, no gap), a Merkle root per table of the
//! leaves the commit wrote (RFC 6962, section 2.1) and the previous block's head. The head is `base::leaf`'s one formula
//! over those fields. A leaf's path to its block's root (RFC 6962, section 2.1.1) proves an earlier version of a unit in
//! the published chain. Verifying names each tampering as a typed finding. No SQL and no database library: the engine
//! stores the blocks and hands back the leaves its rows recompute to.

pub mod block;
pub mod count;
pub mod head;
pub mod leaves;
pub mod publish;
pub mod refusal;
pub mod refusal_log;
pub mod row;
pub mod sequence;
pub mod table;
pub mod tip;
pub mod tree;
pub mod verify;
pub mod wall_root;
pub mod written;
