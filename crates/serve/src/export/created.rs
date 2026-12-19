//! The making of a kind's table.

use super::column::Column;
use base::id::Uuid;
use sea_query::{Alias, ColumnDef, ColumnType, Index, Table};
use std::collections::BTreeMap;

/// The column of a unit.
pub(super) const UNIT: &str = "unit";

/// The column of a version's number.
pub(super) const VERSION: &str = "version";

/// The column of the transaction that made a version.
pub(super) const TRANSACTION: &str = "transaction";

/// The column of a version's time, in microseconds since 1970 UTC.
pub(super) const TIME: &str = "time";

/// The table `name`: a unit's columns, its version's three and one column for each fact; keyed by its unit, or, for a history table,
/// by its unit and version.
pub(super) fn created(name: &str, columns: &BTreeMap<Uuid, Column>, history: bool) -> sea_query::TableCreateStatement {
    let mut table = Table::create();
    let _named = table.table(Alias::new(name));
    if history {
        let _unit = table.col(ColumnDef::new_with_type(Alias::new(UNIT), ColumnType::Uuid).not_null());
    } else {
        let _unit = table.col(ColumnDef::new_with_type(Alias::new(UNIT), ColumnType::Uuid).not_null().primary_key());
    }
    let _version = table.col(ColumnDef::new_with_type(Alias::new(VERSION), ColumnType::BigInteger).not_null());
    let _transaction = table.col(ColumnDef::new_with_type(Alias::new(TRANSACTION), ColumnType::Uuid).not_null());
    let _time = table.col(ColumnDef::new_with_type(Alias::new(TIME), ColumnType::BigInteger).not_null());
    for (attribute, column) in columns {
        let _fact = table.col(ColumnDef::new_with_type(Alias::new(attribute.to_string()), column.postgres()).null());
    }
    if history {
        let _key = table.primary_key(Index::create().col(Alias::new(UNIT)).col(Alias::new(VERSION)));
    }
    table
}
