//! Writes a source as its cells.

use crate::stored::Cell;
use crate::trigger::names::Column;
use base::refusal::Refusal as UnitRefusal;
use trigger::source::{By, Source};

impl Column {
    /// The source's cells of its trigger's row, in the order of `SOURCE`: the values of its case, one for each column the case
    /// holds (`held`), in that order, and each other column absent in the kind the store reads it back as.
    ///
    /// # Errors
    /// `StatementMismatch` when the case's values are not as many as the columns it holds.
    pub(super) fn source_cells(source: &Source) -> Result<Vec<Cell>, UnitRefusal> {
        let values = match source {
            Source::Signed(proof) => vec![Cell::Id(proof.key()), Cell::Bytes(proof.signature().to_vec())],
            Source::Caused(caused) => {
                let mut values = vec![Cell::Text(caused.kind().to_owned()), Cell::Int(caused.version())];
                match caused.by() {
                    By::Time(due) => values.push(Cell::Time(due)),
                    By::Act(act) => values.push(Cell::Id(act)),
                    By::TimeOn { due, node } => values.extend([Cell::Time(due), Cell::Id(node)]),
                    By::ActOn { act, unit } => values.extend([Cell::Id(act), Cell::Id(unit)]),
                }
                values
            }
        };
        let held = Self::held(&source.case());
        let mut values = values.into_iter();
        let mut cells = Vec::new();
        for (column, kind) in Self::source() {
            cells.push(if held.contains(&column) { values.next().ok_or(UnitRefusal::StatementMismatch)? } else { Cell::Absent(kind) });
        }
        match values.next() {
            None => Ok(cells),
            Some(_left_over) => Err(UnitRefusal::StatementMismatch),
        }
    }
}
