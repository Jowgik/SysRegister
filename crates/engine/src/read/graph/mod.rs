//! The hops of a graph read at one head of the wall (ADR 0019): a unit by id, the units of a kind, a node by id, a unit's nodes, a
//! node's members, a unit's facts, its versions and its state as of a time, each read through the store's fixed statement shapes
//! (`Read` of one unit's table, the store's current-facts shape) inside one database transaction of one snapshot (`Head`), so every
//! hop of one tree answers the same moment. The tree itself, its ceiling and its declarations are the contract's (`contract::graph`);
//! the walk over it is the front's (`serve::reading::graph`). A hop that lists rows answers them `Unreached` until the reader's read
//! scope is laid over them (`Unreached::within`), so no listed row is returned that the read grant does not reach; a hop under a unit
//! takes the scope that reached the unit and refuses one it does not reach, and a fact passes only where the scope reads it
//! (`ReadScope::reads`).

pub mod head;
pub mod hops;
pub mod unreached;

pub use head::Head;
pub use unreached::{Listed, Unreached};
