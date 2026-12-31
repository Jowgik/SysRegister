//! Writes an outcome as its cells.

use crate::stored::Cell;
use crate::transaction::names::Column;
use base::refusal::Refusal as UnitRefusal;
use transaction::outcome::{Cause, Outcome, Tag};

impl Column {
    /// The outcome as its cells, in the order of `OUTCOME`: each column its case does not hold is absent in its kind, and each it
    /// holds takes the case's next value, the form the leaf holds it in (`transaction::outcome::Outcome::fields`).
    ///
    /// # Errors
    /// `StatementMismatch` when the case's values are not as many as the columns it holds.
    pub(super) fn outcome_cells<C: Cause>(outcome: Outcome<C>) -> Result<Vec<Cell>, UnitRefusal> {
        let (case, values) = match outcome {
            Outcome::Applied => (Tag::Applied, Vec::new()),
            Outcome::Refused(cause) => (Tag::Refused, vec![Cell::Int(cause.number()), Cell::Bytes(cause.passage_bytes())]),
        };
        let held = Self::held(&case);
        let mut values = values.into_iter();
        let mut cells = Vec::new();
        for (column, kind) in Self::outcome() {
            cells.push(if held.contains(&column) { values.next().ok_or(UnitRefusal::StatementMismatch)? } else { Cell::Absent(kind) });
        }
        match values.next() {
            None => Ok(cells),
            Some(_left_over) => Err(UnitRefusal::StatementMismatch),
        }
    }
}
