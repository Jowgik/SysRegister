//! One row of a kind's table.

use super::column::Column;
use super::literal::text;
use super::stood::Stood;
use base::id::Uuid;
use contract::refusal::Refusal;
use sea_query::{Expr, Value};
use std::collections::BTreeMap;

/// One row of a kind's table: the unit, the version's three columns and each fact column, null where the state holds no fact.
pub(super) fn row(unit: Uuid, stood: &Stood, columns: &BTreeMap<Uuid, Column>) -> Result<Vec<Expr>, Refusal> {
    let mut cells = vec![text(&unit.to_string()), Expr::val(Value::BigInt(Some(stood.version))), text(&stood.transaction.to_string()), Expr::val(Value::BigInt(Some(stood.time)))];
    for (attribute, column) in columns {
        cells.push(match stood.facts.get(attribute) {
            Some(value) => column.cell(value)?,
            None => Expr::val(Value::String(None)),
        });
    }
    Ok(cells)
}
