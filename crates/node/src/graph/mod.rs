//! Nesting: a node is a member of a node (a block of units, a module of blocks; founder-rulings.md#atoms-and-units, "each
//! layer of graphs are consisting of subgraphs"). The walk goes from a node to the nodes it is a member of, and on. It
//! always ends: a node is entered once, so a loop among nodes cannot hang it. A join that would close a loop is refused
//! (`Roster::admit`, `NodeLoop`; founder-rulings.md#place, "A"), so a roster the engine wrote has none; the walk still
//! reports one it meets in rows read from outside (`Walk::looped`, and `Roster::looped` for the nodes on one, found by
//! `from_latest` through this one detector). The bound is the caller's, as no number is ruled.

mod loops;
pub mod walk;
mod walking;

pub use walk::{Shape, Walk};
