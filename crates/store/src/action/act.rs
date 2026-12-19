//! The rows an act writes, in the one order its tables refer to one another.

use crate::stored::{Insert, Sink};
use action::act::Act;
use node::fact::Checked;
use transaction::outcome::Cause;
use base::refusal::Refusal as UnitRefusal;

/// Every row the act writes, in the order the tables refer to one another: its trigger, its node, its action and the
/// action's facts, its transaction (applied or refused, by this one path: its header, its facts and its paths, none for a
/// refused one), the `record` rows its transaction made (an applied act's starts, facts, lines and versions, none for a
/// refused one), then its memberships, which name the units those rows started; the grant rows are the engine's (`engine::grant`), given as `grants`; the nodes its request began and their grant rows come
/// right after its transaction's header, before the act node's row, which names the grant the act used. The one
/// list of the act's write set.
///
/// # Errors
/// The abstract unit's refusal when a row cannot be built into a statement.
pub fn rows<C: Cause, F: Checked>(act: &Act<C, F>, grants: Vec<Insert>, record: Vec<Insert>) -> Result<Vec<Insert>, UnitRefusal> {
    let (mut rows, tail) = rows_around(act, grants)?;
    rows.extend(record);
    rows.extend(tail);
    Ok(rows)
}

/// The act's write set around its `record` rows, in the same one order as `rows`, which is made of it: the rows before the
/// record rows (the trigger to the transaction's paths) and the rows after them (the memberships). A writer that inserts the
/// record rows many to a statement inserts these two lists around them.
///
/// # Errors
/// The abstract unit's refusal when a row cannot be built into a statement.
pub fn rows_around<C: Cause, F: Checked>(act: &Act<C, F>, grants: Vec<Insert>) -> Result<(Vec<Insert>, Vec<Insert>), UnitRefusal> {
    let mut head = Vec::new();
    head_into(act, &mut head, |rows| {
        rows.extend(grants);
        Ok(())
    })?;
    let mut tail = Vec::new();
    tail_into(act, &mut tail)?;
    Ok((head, tail))
}

/// The rows before the act's record rows, put in the one order of `rows`: the trigger to the transaction's paths. `engine_rows` puts
/// the rows the engine writes itself for the nodes the act began, at their place in the order.
///
/// # Errors
/// The sink's refusal of a row, or of the engine's rows.
pub fn head_into<C: Cause, F: Checked, K: Sink>(act: &Act<C, F>, sink: &mut K, engine_rows: impl FnOnce(&mut K) -> Result<(), K::Refusal>) -> Result<(), K::Refusal> {
    let (action, transaction) = (act.action(), act.transaction());
    crate::trigger::rows_into(act.trigger(), sink)?;
    crate::node::rows_into(act.node(), sink)?;
    sink.put(&action.row())?;
    for fact in action.fact_rows() {
        sink.put(&fact)?;
    }
    sink.put(transaction.header())?;
    // The nodes the request began, and the grant rows of those that are grant nodes, come before the act node's row: the
    // grant a founding act used is a node it began itself.
    for each in act.nodes() {
        crate::node::rows_into(each, sink)?;
    }
    // A later version of a node whose facts the act changed: its node is stored, so only the version's rows.
    for each in act.changed() {
        crate::node::version_rows_into(each, sink)?;
    }
    engine_rows(sink)?;
    sink.put(act.record())?;
    for fact in transaction.fact_rows() {
        sink.put(&fact)?;
    }
    for path in transaction.rows() {
        sink.put(&path)?;
    }
    Ok(())
}

/// The rows after the act's record rows, put in order: its memberships, which name the units the record rows started.
///
/// # Errors
/// The sink's refusal of a row.
pub fn tail_into<C: Cause, F: Checked, K: Sink>(act: &Act<C, F>, sink: &mut K) -> Result<(), K::Refusal> {
    for change in act.changes().as_slice() {
        sink.put(change)?;
    }
    Ok(())
}
