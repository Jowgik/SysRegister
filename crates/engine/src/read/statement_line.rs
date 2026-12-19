//! One line of a unit's statement.

/// One line of a unit's statement in a measure (`Walls::statement`): the holding line as stored and the time of the act that moved it.
#[derive(Debug, Clone)]
pub struct StatementLine {
    pub(super) row: record::value::HoldingRow<base::mark::Read>,
    pub(super) time: i64,
}

impl StatementLine {
    /// The holding line: its transaction, its place in it, its amount and the balance after it.
    #[must_use]
    pub const fn row(&self) -> &record::value::HoldingRow<base::mark::Read> {
        &self.row
    }

    /// The time of the act that moved it, in microseconds.
    #[must_use]
    pub const fn time(&self) -> i64 {
        self.time
    }
}
