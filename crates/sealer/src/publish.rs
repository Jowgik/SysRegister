//! The sealer's public key published beside its heads (design.md E5 and section 8: "heads signed by a separate sealer and anchored
//! outside", the sealer writing to the head store in the second account; docs/defects.md row V3). A verifier outside the product's host
//! reads a wall's heads and the key that signed them from the same store, which the product's host cannot replace.
//!
//! The key name is `sealers/<wall>`, the wall's id hyphenated, outside every wall's `heads/<wall>/` listing; its object holds the
//! key's 32 bytes (RFC 8032). Every wall belongs to one product, whose one sealer signs all its walls, so a wall's name holds its
//! product's key. It is written by the head store's one writer (`S3Heads`), before the first head that store writes for the wall in a
//! process, through the store's one write of an object (`S3Heads::written_once`): once, under Object Lock, never replaced. A name
//! that already holds the same key is the key published; one that holds another key is refused `SealerKeyConflict`, and the head is
//! not written. What is read is the first version written (`S3Heads::first_written`), so a version put over the key is never read.

mod ensured;
mod key_name;
mod walls;

pub(crate) use ensured::ensure;
pub use key_name::name;
pub use walls::none_published;
