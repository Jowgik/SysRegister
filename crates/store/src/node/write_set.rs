//! Lists the rows a node writes.

use crate::stored::Sink;
use base::refusal::Refusal as UnitRefusal;
use node::fact::Checked;
use node::{Node, State};

/// Every row the node writes, put in the order the tables refer to one another: its row, then its first version's rows
/// (`version_rows_into`). The one list of the node's write set.
///
/// # Errors
/// The sink's refusal of a row.
pub fn rows_into<F: Checked, K: Sink>(node: &Node<F>, sink: &mut K) -> Result<(), K::Refusal> {
    sink.put(node.header())?;
    version_rows_into(node.state(), sink)
}

/// The rows one version of a node writes, put in order: the version, its facts and its current row. The first version's, by
/// `rows_into`, and a later one's (a node whose facts an act changed, Decided 2026-11-14b, C), by the act's write set.
///
/// # Errors
/// The sink's refusal of a row.
pub fn version_rows_into<F: Checked, K: Sink>(state: &State<F>, sink: &mut K) -> Result<(), K::Refusal> {
    sink.put(state.version())?;
    for fact in state.fact_rows() {
        sink.put(&fact)?;
    }
    sink.put(&state.current())
}

/// Every row the node writes, as inserts (`rows_into`).
///
/// # Errors
/// The abstract unit's refusal when a row cannot be built into a statement.
pub fn rows<F: Checked>(node: &Node<F>) -> Result<Vec<crate::stored::Insert>, UnitRefusal> {
    let mut rows = Vec::new();
    rows_into(node, &mut rows)?;
    Ok(rows)
}

/// The rows one version of a node writes, as inserts (`version_rows_into`).
///
/// # Errors
/// The abstract unit's refusal when a row cannot be built into a statement.
pub fn version_rows<F: Checked>(state: &State<F>) -> Result<Vec<crate::stored::Insert>, UnitRefusal> {
    let mut rows = Vec::new();
    version_rows_into(state, &mut rows)?;
    Ok(rows)
}
