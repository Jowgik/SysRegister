//! A fact column as Postgres holds it.

use super::column::Column;
use super::literal::literal;
use base::fact::{FactType, FactValue};
use contract::refusal::Refusal;
use sea_query::{ColumnType, Expr, Value};

impl Column {
    /// The Postgres type of the column.
    pub(super) const fn postgres(&self) -> ColumnType {
        match self {
            Self::Typed(FactType::Time | FactType::Amount | FactType::Number) => ColumnType::BigInteger,
            Self::Typed(FactType::YesNo) => ColumnType::Boolean,
            Self::Typed(FactType::Text) => ColumnType::Text,
            Self::Typed(FactType::Bytes) | Self::Encoded => ColumnType::Blob,
            Self::Typed(FactType::Decimal) => ColumnType::Decimal(None),
        }
    }

    /// The literal of `value` in this column: the value itself in a typed column, its encoding in an encoded one.
    pub(super) fn cell(&self, value: &FactValue) -> Result<Expr, Refusal> {
        match self {
            Self::Encoded => Ok(Expr::val(Value::Bytes(Some(value.encode())))),
            Self::Typed(_typed) => literal(value),
        }
    }
}
