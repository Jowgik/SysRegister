//! Paths (founder-rulings.md#value, rules 2 and 5): each path is a line of a transaction, a measure, an amount, the unit it leaves
//! and the unit it reaches, numbered from 1 and never by a caller, and the nets the paths of one transaction come to, the one
//! source of a holding's change (`Holdings::of`). A path's row, the wall and the transaction that hold it, is the transaction
//! unit's (`transaction::path::Row`); the path and its nets are here, below it, because a holding is made from them.

mod move_bytes;
pub mod moving;
pub mod nets;
pub mod numbered;

pub use moving::Move;
pub use nets::Nets;
pub use numbered::Path;
