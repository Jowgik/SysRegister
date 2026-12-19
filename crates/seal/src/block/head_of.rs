//! The one formula of a block's head.

use super::entry::Entry;
use super::previous::Previous;
use super::sealed_block::Block;
use super::stored_block::Stored;
use crate::refusal::Refusal;
use crate::table::Table;
use base::id::Uuid;
use base::leaf::{Domain, Field};
use std::collections::BTreeMap;

impl Block {
    /// The head of a block's fields; the map holds the tables in ascending order, the order of the formula.
    pub(super) fn head_of(wall: Uuid, sequence: i64, previous: Previous, wall_root: [u8; 32], entries: &BTreeMap<Table, Entry>) -> Result<[u8; 32], Refusal> {
        let mut fields = Vec::with_capacity(entries.len().checked_mul(3).and_then(|cells| cells.checked_add(5)).ok_or(Refusal::CountBeyondRange)?);
        fields.push(Field::Id(wall));
        fields.push(Field::Int(sequence));
        fields.push(match previous {
            Previous::First => Field::Absent,
            Previous::After(head) => Field::Leaf(head),
        });
        fields.push(Field::Leaf(wall_root));
        fields.push(Field::Int(i64::try_from(entries.len()).map_err(|_beyond| Refusal::CountBeyondRange)?));
        for (table, entry) in entries {
            fields.push(Field::Text(table.clone().name().into()));
            fields.push(Field::Int(entry.count));
            fields.push(Field::Leaf(entry.root));
        }
        Domain::Block.leaf(&fields).map_err(Refusal::from)
    }
}

impl Stored {
    /// The head of this block's fields as they stand now.
    ///
    /// # Errors
    /// The abstract unit's refusal from the hash.
    pub fn recomputed(&self) -> Result<[u8; 32], Refusal> {
        Block::head_of(self.wall, self.sequence, self.previous.clone(), self.wall_root, &self.entries)
    }
}
