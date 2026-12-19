//! The lines one transaction gives its rows.

use super::number::{FIRST, take};
use crate::refusal::Refusal;

/// The next line of facts and the next line of holdings in one transaction, counted from 1 across every unit the transaction
/// changes. Only the crate numbers a row, so no caller chooses a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lines {
    facts: i64,
    holdings: i64,
}

impl Lines {
    /// The lines of a transaction that has written no row.
    #[must_use]
    pub const fn begin() -> Self {
        Self { facts: FIRST, holdings: FIRST }
    }

    /// The line of the next fact row, and the count moves on.
    pub(crate) fn fact(&mut self) -> Result<i64, Refusal> {
        take(&mut self.facts)
    }

    /// The line of the next holding row, and the count moves on.
    pub(crate) fn holding(&mut self) -> Result<i64, Refusal> {
        take(&mut self.holdings)
    }
}
