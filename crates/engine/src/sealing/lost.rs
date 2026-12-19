//! A row of the wall its unit refused to read.

use super::reached::Reached;
use crate::refusal::Refusal;
use base::id::Uuid;
use seal::table::Table as SealTable;

/// A row of the wall its unit refused to read: what its key says it hangs on, the table it belongs to, and the code of the refusal.
/// The verification names it at the commit its key belongs to, or as an orphan row when no commit has the key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Lost {
    pub(super) reached: Reached,
    pub(super) key: Carried,
    pub(super) table: SealTable,
    pub(super) refusal: Refusal,
}

/// The key a row the verification cannot read carries: read, or itself unreadable, with the unit's refusal of the key cell.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Carried {
    /// The key, read.
    Key(Uuid),
    /// The key column the unit could not read, and its refusal.
    Unreadable(Refusal),
}
