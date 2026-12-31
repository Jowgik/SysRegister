//! One act of the record.

use crate::command::Sent;
use crate::recorded::entry::{Entry, Kept};
use crate::recorded::unkept::Unkept;
use crate::refusal_units::{RefusalSealRow, RefusalUnitRow};
use base::id::Uuid;
use base::mark::Read;
use record::state::VersionRow;

/// One act of the record: its place, its block's head and the wall's root the block holds, its transaction (or the repeat it is),
/// its command, the versions it made, the units its refusal names with the block of the wall's log that seals them, and the tree path
/// stored under its transaction.
#[derive(Debug, Clone)]
pub struct Act {
    pub(super) sequence: i64,
    pub(super) head: [u8; 32],
    pub(super) root: [u8; 32],
    pub(super) entry: Entry,
    pub(super) versions: Vec<VersionRow<Read>>,
    pub(super) units: Vec<RefusalUnitRow<Read>>,
    /// The block of the wall's log that seals those units, none for an act that names none.
    pub(super) units_seal: Option<RefusalSealRow<Read>>,
    pub(super) path: Vec<(i64, u128, [u8; 32])>,
}

impl Act {
    /// What the block seals: the act's transaction, or the repeat.
    #[must_use]
    pub const fn entry(&self) -> &Entry {
        &self.entry
    }

    /// The act's transaction, or the repeat's trigger: the id a finding names.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        match &self.entry {
            Entry::Act(header, _kept) => header.id(),
            Entry::Repeat(row, _cause, _history) => row.trigger(),
        }
    }

    /// The act's place in the wall's sequence.
    #[must_use]
    pub const fn sequence(&self) -> i64 {
        self.sequence
    }

    /// The command stored with the act, as its bytes; a repeat holds its command in its own row.
    ///
    /// # Errors
    /// `Unkept::Missing` for an act with no command stored.
    pub fn stored(&self) -> Result<&[u8], Unkept> {
        match &self.entry {
            Entry::Act(_header, Kept::Row(row)) => Ok(row.stored()),
            Entry::Act(_header, Kept::Missing) => Err(Unkept::Missing),
            Entry::Repeat(row, _cause, _history) => Ok(row.stored()),
        }
    }

    /// The command stored with the act or the repeat, read back.
    ///
    /// # Errors
    /// `Unkept::Missing` for an act with no command stored; `Unkept::Unreadable` with the refusal of bytes that are no command.
    pub(crate) fn sent(&self) -> Result<Sent, Unkept> {
        match &self.entry {
            Entry::Act(_header, Kept::Row(row)) => row.sent().map_err(Unkept::Unreadable),
            Entry::Act(_header, Kept::Missing) => Err(Unkept::Missing),
            Entry::Repeat(row, _cause, _history) => row.sent().map_err(Unkept::Unreadable),
        }
    }
}
