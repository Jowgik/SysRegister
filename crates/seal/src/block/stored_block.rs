//! A block as the store holds it.

use super::entry::Entry;
use super::previous::Previous;
use crate::refusal::Refusal;
use crate::sequence;
use crate::table::Table;
use base::id::Uuid;
use std::collections::BTreeMap;

/// A block as the store holds it. Its head is the one the store gives, not checked here: a block whose head is not the
/// head of its fields is what `recomputed` and the verifier exist to name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stored {
    pub(super) wall: Uuid,
    pub(super) sequence: i64,
    pub(super) previous: Previous,
    pub(super) wall_root: [u8; 32],
    pub(super) entries: BTreeMap<Table, Entry>,
    pub(super) head: [u8; 32],
}

impl Stored {
    /// A block as the store holds it. The tables come in any order; the map holds them in ascending order.
    ///
    /// # Errors
    /// `SequenceNotPositive` when the number is below 1; `BlockWithoutEntries` when it holds no table; `TableRepeated` when
    /// it names a table twice.
    pub fn parse(wall: Uuid, sequence: i64, previous: Previous, wall_root: [u8; 32], entries: Vec<(Table, Entry)>, head: [u8; 32]) -> Result<Self, Refusal> {
        let sequence = sequence::parse(sequence)?;
        let mut by_table = BTreeMap::new();
        for (table, entry) in entries {
            if by_table.insert(table, entry).is_some() {
                return Err(Refusal::TableRepeated);
            }
        }
        if by_table.is_empty() {
            return Err(Refusal::BlockWithoutEntries);
        }
        Ok(Self { wall, sequence, previous, wall_root, entries: by_table, head })
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The commit's number in its wall.
    #[must_use]
    pub const fn sequence(&self) -> i64 {
        self.sequence
    }

    /// The block before.
    #[must_use]
    pub fn previous(&self) -> Previous {
        self.previous.clone()
    }

    /// The wall's root after the commit.
    #[must_use]
    pub const fn wall_root(&self) -> [u8; 32] {
        self.wall_root
    }

    /// Each table the block holds, in ascending order.
    #[must_use]
    pub const fn entries(&self) -> &BTreeMap<Table, Entry> {
        &self.entries
    }

    /// The head as stored.
    #[must_use]
    pub const fn head(&self) -> [u8; 32] {
        self.head
    }

    /// What the block holds for `table`.
    #[must_use]
    pub fn entry(&self, table: &Table) -> Option<&Entry> {
        self.entries.get(table)
    }
}
