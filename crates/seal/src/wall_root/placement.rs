//! The place of an id in the wall's tree.

use crate::refusal::Refusal;
use base::id::Uuid;

/// How many bits an id has, so the highest level a branch can stand at: the root's, when two ids differ in the highest bit.
pub(super) const BITS: u32 = u128::BITS;

pub(super) fn place(unit: Uuid) -> u128 {
    unit.as_u128()
}

/// The level at which `low` and `high` part: one above their highest differing bit, 0 when they are the same id.
pub(super) fn parting(low: u128, high: u128) -> Result<u32, Refusal> {
    let same = (low ^ high).leading_zeros();
    u128::BITS.checked_sub(same).ok_or(Refusal::CountBeyondRange)
}

/// The ids' bits above `level`: the place of a branch at that level. At the highest level no bit lies above, so its one
/// place is 0.
pub(super) fn prefix(at: u128, level: u32) -> Result<u128, Refusal> {
    if level == BITS {
        return Ok(0);
    }
    let shift = level;
    at.checked_shr(shift).ok_or(Refusal::CountBeyondRange)
}
