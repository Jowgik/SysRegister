//! A block whose head is the head of its fields.

use super::entry::Entry;
use super::previous::Previous;
use crate::refusal::Refusal;
use crate::table::Table;
use base::id::Uuid;
use std::collections::BTreeMap;

/// One commit's seal whose head is the head of its fields: made by the writer, or taken from a chain found intact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub(super) wall: Uuid,
    pub(super) sequence: i64,
    pub(super) previous: Previous,
    pub(super) wall_root: [u8; 32],
    pub(super) entries: BTreeMap<Table, Entry>,
    pub(super) head: [u8; 32],
}

impl Block {
    /// A new block: its head is made here by the one formula, never given.
    pub(crate) fn made(wall: Uuid, sequence: i64, previous: Previous, wall_root: [u8; 32], entries: BTreeMap<Table, Entry>) -> Result<Self, Refusal> {
        let head = Self::head_of(wall, sequence, previous.clone(), wall_root, &entries)?;
        Ok(Self { wall, sequence, previous, wall_root, entries, head })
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

    /// Each table the commit wrote, in ascending order.
    #[must_use]
    pub const fn entries(&self) -> &BTreeMap<Table, Entry> {
        &self.entries
    }

    /// The head, which is the head of the fields.
    #[must_use]
    pub const fn head(&self) -> [u8; 32] {
        self.head
    }

    /// What the commit wrote in `table`, when it wrote in it.
    #[must_use]
    pub fn entry(&self, table: &Table) -> Option<&Entry> {
        self.entries.get(table)
    }
}
