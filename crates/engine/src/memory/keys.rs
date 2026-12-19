//! Folds the origin keys of the wall.

use super::whole::Memory;
use crate::refusal::Refusal;
use base::id::Uuid;
use trigger::key::KeySet;

impl Memory {
    /// The origin keys of `wall` (design.md E1): every key row memory holds, each ended by the end row that names it. What a
    /// proof is checked against and an act's key changes are decided from, never read from the database after the load.
    ///
    /// # Errors
    /// The trigger unit's refusal when the rows do not fold to a set of keys.
    pub fn origin_keys(&self, wall: Uuid) -> Result<KeySet, Refusal> {
        Ok(KeySet::of(wall, &self.key_rows, &self.key_ends)?)
    }
}
