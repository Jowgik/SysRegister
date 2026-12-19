//! Writes a claim as its cells.

use crate::stored::Cell;
use trigger::claim::Claim;

/// The claim's cells of its trigger's row, in the order of the triggers table's columns, which hold the writer's `time`
/// between the payload and the custom key.
pub(super) fn claim_cells(claim: &Claim, time: i64) -> [Cell; 8] {
    [
        Cell::Id(claim.wall()),
        Cell::Id(claim.id()),
        Cell::Id(claim.origin()),
        Cell::Id(claim.agent()),
        Cell::Id(claim.action()),
        Cell::Leaf(claim.payload()),
        Cell::Time(time),
        Cell::from(claim.custom()),
    ]
}
