//! The head store (design.md section 8: the signed head is written to a store that is not the record's database). This is its
//! write side: a trait in a crate the engine does not depend on, so the engine has no path to a write. The read side the engine
//! holds is `seal::head::HeadSource`. `MemoryHeads` is the one implementation here: a store in the sealer's own memory. A store
//! over a separate database, role and host is an implementation of the same trait in the sealer's process, and is his to set;
//! a store over a network is a `HeadWriter` (`crate::s3`).

pub mod memory;
pub mod writer;

pub use memory::MemoryHeads;
pub use writer::HeadWriter;
