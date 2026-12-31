//! The bytes that carry a block.

use super::entry::Entry;
use super::previous::{Previous, PreviousCase};
use super::stored_block::Stored;
use crate::refusal::Refusal;
use crate::table::Table;
use base::codec::{Part, Put, Take};

/// A block as the bytes that carry it (a declaring act a move carries): the wall, the number, the block before by its case, the
/// wall's root, each table with its count and root, then the head.
impl Part for Stored {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.id(self.wall);
        put.number(self.sequence);
        put.number(self.previous.number());
        match self.previous {
            Previous::First => {}
            Previous::After(head) => put.extend_from_slice(&head),
        }
        put.extend_from_slice(&self.wall_root);
        put.count(self.entries.len());
        for (table, entry) in &self.entries {
            put.number(table.number());
            put.number(entry.count);
            put.extend_from_slice(&entry.root);
        }
        put.extend_from_slice(&self.head);
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let (wall, sequence) = (take.id()?, take.number()?);
        let previous = match PreviousCase::from_number(take.number()?)? {
            PreviousCase::First => Previous::First,
            PreviousCase::After => Previous::After(take.fixed::<32>()?),
        };
        let wall_root = take.fixed::<32>()?;
        let mut entries = Vec::new();
        for _entry in 0..take.count()? {
            let table = Table::from_number(take.number()?)?;
            let written = take.number()?;
            entries.push((table, Entry::of(written, take.fixed::<32>()?)?));
        }
        let head = take.fixed::<32>()?;
        Self::parse(wall, sequence, previous, wall_root, entries, head)
    }
}
