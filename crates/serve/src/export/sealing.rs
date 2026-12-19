//! One transaction a block of the export's range seals.

use base::id::Uuid;

/// One transaction a block of the export's range seals, applied or refused: its block's number, its id, its trigger and its leaf,
/// as the wall's record holds them.
#[derive(Debug)]
pub struct Sealing {
    pub(super) sequence: i64,
    pub(super) transaction: Uuid,
    pub(super) trigger: Uuid,
    pub(super) leaf: [u8; 32],
}
