//! Shapes a stored block as its answer.

use crate::anchored::declaring::{BlockAnswer, EntryAnswer};
use crate::wire::base64;
use seal::block::{Previous, Stored};

impl BlockAnswer {
    /// The block `block`: the one shaping of a stored block, which a declaring act and an export's history both answer.
    pub(crate) fn of(block: &Stored) -> Self {
        let entries = block.entries().iter().map(|(table, entry)| EntryAnswer { table: String::from(table.clone().name()), count: entry.count(), root: base64(&entry.root()) }).collect();
        let previous = match block.previous() {
            Previous::First => None,
            Previous::After(head) => Some(base64(&head)),
        };
        Self { wall: block.wall().to_string(), sequence: block.sequence(), previous, wall_root: base64(&block.wall_root()), entries, head: base64(&block.head()) }
    }
}
