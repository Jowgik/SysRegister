//! The end of a declaration, as stated.

use super::declared::Declared;
use crate::declaration::refusal::Refusal;
use base::id::{self, Uuid};
use record::line;

/// The end of a declaration, as stated: the transaction and line of the declaration it names, which is also the key the
/// declarations and their ends are held by. Made only by `parse`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ending {
    tx: Uuid,
    line: i64,
}

impl Ending {
    /// Outside text naming the declaration's transaction and its line.
    ///
    /// # Errors
    /// The abstract unit's refusal when the text is no id of version 7; the record unit's when the line is below 1.
    pub fn parse(tx: &str, line: i64) -> Result<Self, Refusal> {
        Self::stored(id::parse(tx)?, line)
    }

    /// The end of the declaration `row`, which the engine read: an end is made from a row that exists.
    pub(crate) fn of<D: Declared>(row: &D) -> Self {
        Self { tx: row.tx(), line: row.line() }
    }

    /// The declaration an end row read back names: its transaction and its line, through the line's own parser.
    ///
    /// # Errors
    /// The record unit's refusal when the line is below 1.
    pub fn stored(tx: Uuid, line: i64) -> Result<Self, Refusal> {
        Ok(Self { tx, line: line::parse(line)? })
    }

    /// The transaction of the declaration it ends.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The line of the declaration it ends.
    #[must_use]
    pub const fn line(&self) -> i64 {
        self.line
    }
}
