//! A wall's acts as the store holds them.

use crate::recorded::act::Act;
use base::id::Uuid;
use base::mark::Read;
use trigger::key::KeyRow;
use trigger::key::KeyEndRow;

// What a record holds it read back from the store: every row here is a read row (`base::mark::Read`). A replay writes through
// the writer, which lends its own rows.

/// A wall's acts as the store holds them, in the order of the wall's sequence.
#[derive(Debug)]
pub struct Record {
    pub(super) wall: Uuid,
    pub(super) acts: Vec<Act>,
    pub(super) keys: Vec<KeyRow<Read>>,
    pub(super) ends: Vec<KeyEndRow<Read>>,
}

impl Record {
    /// The acts, in the order of the wall's sequence.
    #[must_use]
    pub fn acts(&self) -> &[Act] {
        &self.acts
    }
}
