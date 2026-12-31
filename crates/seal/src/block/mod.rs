//! Block (founder-rulings.md#hash-and-seal): the seal of one commit. It holds the wall, the commit's
//! number in that wall, the wall's root after the commit, for each table the commit wrote the leaf count and the Merkle root (a table the commit did not
//! write is absent), and the previous block's head. Its head is `base::leaf`'s one formula in the `Block` domain over
//! those fields in a fixed order:
//!
//! - the wall's id;
//! - the number;
//! - the previous head, or an explicit absence for the first block;
//! - the wall's root after the commit (design.md 4.6), so the signed head holds it;
//! - how many tables;
//! - then for each table in ascending order: its name as text, its leaf count, its root.
//!
//! Each head commits to the whole chain before it, so a block changed or removed breaks every head after it.
//!
//! Two types hold a block, and the compiler tells them apart. A `Block` is one whose head is the head of its fields: it is
//! made by the writer's `Tip::seal`, or it comes out of a chain the verifier found intact (`verify::Intact`). A `Stored`
//! is a block as the store gives it, its head as stored and not checked: a block whose head is not the head of its fields
//! is what the verifier exists to name, and nothing that needs a trustworthy block takes a `Stored`.

pub mod entry;
pub mod head_of;
pub mod previous;
mod proves;
pub mod sealed_block;
pub mod stored_block;
mod stored_bytes;
mod turned;

pub use entry::Entry;
pub use previous::{Previous, PreviousCase};
pub use sealed_block::Block;
pub use stored_block::Stored;
