//! Shapes a wall's signed history as its answer.

use crate::anchored::{BlockAnswer, HeadAnswer};
use crate::export::dump::{HistoryAnswer, SealedTransactionAnswer};
use crate::wire::base64;
use seal::block::Stored;
use seal::head::SignedHead;

impl HistoryAnswer {
    /// The history of `blocks`, `heads` and `transactions`, each given in the order of the wall's sequence.
    #[must_use]
    pub fn of<'a>(blocks: impl Iterator<Item = &'a Stored>, heads: &[SignedHead], transactions: Vec<SealedTransactionAnswer>) -> Self {
        Self { blocks: blocks.map(BlockAnswer::of).collect(), heads: heads.iter().map(HeadAnswer::of).collect(), transactions }
    }
}

impl SealedTransactionAnswer {
    /// The transaction `id`, sealed by the block numbered `sequence`, made under the trigger `trigger` whose claim signs the
    /// command hash `command`, with its leaf `leaf`.
    #[must_use]
    pub fn of(id: base::id::Uuid, sequence: i64, trigger: base::id::Uuid, command: [u8; 32], leaf: [u8; 32]) -> Self {
        Self { id: id.to_string(), sequence, trigger: trigger.to_string(), command: base64(&command), leaf: base64(&leaf) }
    }
}
