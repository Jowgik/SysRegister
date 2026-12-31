//! The dump's statements, in order.

use super::created::{TIME, TRANSACTION, UNIT, VERSION, created};
use super::inserted::inserted;
use super::literal::text;
use super::row::row;
use super::whole::Export;
use base::id::Uuid;
use contract::refusal::Refusal;
use sea_query::{Alias, ColumnDef, ColumnType, Expr, Index, PostgresQueryBuilder, Table, Value};

/// The table naming each kind's tables.
const KINDS_TABLE: &str = "kinds";

/// The table naming each fact column.
const FACTS_TABLE: &str = "facts";

impl Export {
    /// Every statement of the dump, in order (the format in this module's documentation).
    ///
    /// # Errors
    /// `StatementMismatch` for an insert whose values do not match its columns.
    pub(super) fn statements(&self) -> Result<Vec<String>, Refusal> {
        let mut statements = vec![
            Table::create()
                .table(Alias::new(KINDS_TABLE))
                .col(ColumnDef::new_with_type(Alias::new("kind"), ColumnType::Text).not_null().primary_key())
                .col(ColumnDef::new_with_type(Alias::new("table_name"), ColumnType::Text).not_null())
                .col(ColumnDef::new_with_type(Alias::new("history_table"), ColumnType::Text).not_null())
                .to_string(PostgresQueryBuilder),
            Table::create()
                .table(Alias::new(FACTS_TABLE))
                .col(ColumnDef::new_with_type(Alias::new("table_name"), ColumnType::Text).not_null())
                .col(ColumnDef::new_with_type(Alias::new("attribute"), ColumnType::Uuid).not_null())
                .col(ColumnDef::new_with_type(Alias::new("name"), ColumnType::Text).null())
                .primary_key(Index::create().col(Alias::new("table_name")).col(Alias::new("attribute")))
                .to_string(PostgresQueryBuilder),
        ];
        let mut kind_rows = Vec::with_capacity(self.kinds.len());
        let mut fact_rows = Vec::new();
        let mut tables = Vec::with_capacity(self.kinds.len());
        for (place, kind) in self.kinds.iter().enumerate() {
            let (table, history) = (Self::table(place)?, Self::history(place)?);
            let columns = kind.columns();
            kind_rows.push(vec![text(&kind.kind), text(&table), text(&history)]);
            for attribute in columns.keys() {
                let name = match self.names.get(attribute) {
                    Some(named) => text(named),
                    None => Expr::val(Value::String(None)),
                };
                fact_rows.push(vec![text(&table), text(&attribute.to_string()), name]);
            }
            statements.push(created(&table, &columns, false).to_string(PostgresQueryBuilder));
            statements.push(created(&history, &columns, true).to_string(PostgresQueryBuilder));
            tables.push((table, history, columns));
        }
        inserted(&mut statements, KINDS_TABLE, &["kind", "table_name", "history_table"], kind_rows)?;
        inserted(&mut statements, FACTS_TABLE, &["table_name", "attribute", "name"], fact_rows)?;
        for (kind, (table, history, columns)) in self.kinds.iter().zip(tables) {
            let mut names: Vec<String> = [UNIT, VERSION, TRANSACTION, TIME].iter().map(|fixed| String::from(*fixed)).collect();
            names.extend(columns.keys().map(Uuid::to_string));
            let headed: Vec<&str> = names.iter().map(String::as_str).collect();
            let mut current = Vec::with_capacity(kind.chains.len());
            let mut past = Vec::new();
            for chain in &kind.chains {
                for stood in &chain.versions {
                    past.push(row(chain.unit, stood, &columns)?);
                }
                if let Some(last) = chain.versions.last() {
                    current.push(row(chain.unit, last, &columns)?);
                }
            }
            inserted(&mut statements, &table, &headed, current)?;
            inserted(&mut statements, &history, &headed, past)?;
        }
        Ok(statements)
    }
}
