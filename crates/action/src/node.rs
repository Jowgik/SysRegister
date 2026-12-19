//! The act node's record (docs/design.md, section 3: "Act node. Written once. Trigger, action, transaction, the grants used,
//! the operation and level it entered by. Members derived from the transaction's changes."). An act node is a node of the
//! nodes table with this one row beside it. The row holds what the act is: the transaction it is of, the operation it called
//! and the level it entered by. It holds no membership: the node's members are derived from the act (`Act::members`), never
//! written as membership rows, so no member can be given to an act node and none can be left out of one.
//!
//! The operation and the level are stored as their numbers and read back by the one table (`operation::Operation`,
//! `operation::Level`), never as text.

pub mod act_row;
pub mod used;

pub use act_row::Row;
pub use used::Used;
