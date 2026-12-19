//! Gives a cell as a statement binds it.

use crate::stored::cell::Cell;
use crate::stored::kind::Kind;
use sea_query::Value;

impl Cell {
    /// The value as sea-query binds it.
    #[must_use]
    pub fn value(self) -> Value {
        match self {
            Self::Id(id) => Value::Bytes(Some(id.as_bytes().to_vec())),
            Self::Time(time) => Value::BigInt(Some(time)),
            Self::Int(number) => Value::BigInt(Some(number)),
            Self::Flag(flag) => Value::Bool(Some(flag)),
            Self::Text(text) => Value::String(Some(text)),
            Self::Bytes(bytes) => Value::Bytes(Some(bytes)),
            Self::Leaf(leaf) => Value::Bytes(Some(leaf.to_vec())),
            Self::Absent(Kind::Id | Kind::Bytes | Kind::Leaf) => Value::Bytes(None),
            Self::Absent(Kind::Time | Kind::Int) => Value::BigInt(None),
            Self::Absent(Kind::Flag) => Value::Bool(None),
            Self::Absent(Kind::Text) => Value::String(None),
        }
    }
}
