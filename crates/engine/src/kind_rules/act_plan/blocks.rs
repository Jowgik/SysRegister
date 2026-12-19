//! Names the blocks that contain a unit.

use base::id::Uuid;

/// The blocks that contain a unit (`Standing::blocks_containing`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Blocks {
    /// The wall builds no block yet (design.md 4, Block: "Not designed").
    NotBuilt,
    /// The blocks that contain the unit, by id.
    Containing(Vec<Uuid>),
}
