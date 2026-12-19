//! Reads a unit's statement in a measure.

use super::statement_line::StatementLine;
use super::table::Read;
use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use record::refusal::Refusal as RecordRefusal;
use std::collections::BTreeSet;
use store::record::value::HoldingColumn;
use store::stored::Cell;

impl Walls {
    /// The statement of `unit` in `measure` over the period `from` to `to`, both microseconds and both held: every holding line of the
    /// unit in the measure whose act's time is in the period, each with that time, in the order the acts made them (time, then the
    /// line's place in its transaction). Each line names the transaction that moved it, its amount and the balance after it.
    ///
    /// # Errors
    /// The record's `RowForeign` when a line names a transaction the wall does not hold; the database's refusal and the refusal of a row whose
    /// tag fails.
    pub async fn statement(&self, by: &Writer, unit: Uuid, measure: Uuid, from: i64, to: i64) -> Result<Vec<StatementLine>, Refusal> {
        let asked = Read::<record::value::HoldingRow<base::mark::Read>>::of()?.equals(HoldingColumn::Unit, Cell::Id(unit)).equals(HoldingColumn::Measure, Cell::Id(measure));
        let rows: Vec<record::value::HoldingRow<base::mark::Read>> = self.select(by, &asked).await?;
        let transactions: Vec<Uuid> = rows.iter().map(record::value::HoldingRow::tx).collect::<BTreeSet<Uuid>>().into_iter().collect();
        let times = self.transaction_times(by, &transactions).await?;
        let mut lines = Vec::with_capacity(rows.len());
        for row in rows {
            let time = *times.get(&row.tx()).ok_or(Refusal::Record(RecordRefusal::RowForeign))?;
            if from <= time && time <= to {
                lines.push(StatementLine { row, time });
            }
        }
        lines.sort_by_key(|line| (line.time, line.row.line()));
        Ok(lines)
    }
}
