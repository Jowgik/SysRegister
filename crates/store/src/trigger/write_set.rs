//! Lists the rows a trigger writes.

use crate::stored::Sink;
use base::refusal::Refusal as UnitRefusal;
use trigger::Trigger;

/// Every row the trigger writes, put in the order its tables refer to one another: its row of the triggers table, then its facts.
/// The one list of the trigger's write set.
///
/// # Errors
/// The sink's refusal of a row.
pub fn rows_into<K: Sink>(trigger: &Trigger, sink: &mut K) -> Result<(), K::Refusal> {
    sink.put(&trigger.row())?;
    for fact in trigger.fact_rows() {
        sink.put(&fact)?;
    }
    Ok(())
}

/// Every row the trigger writes, as inserts (`rows_into`).
///
/// # Errors
/// The abstract unit's refusal when a row cannot be built into a statement.
pub fn rows(trigger: &Trigger) -> Result<Vec<crate::stored::Insert>, UnitRefusal> {
    let mut rows = Vec::new();
    rows_into(trigger, &mut rows)?;
    Ok(rows)
}
