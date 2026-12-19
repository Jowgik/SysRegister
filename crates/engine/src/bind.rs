//! Binding (core-rules.md, bar 11): the one place a value sea-query built becomes a value the database library sends. The
//! match over `sea_query::Value` names every variant and has no catch-all arm: the kinds the contract uses (whole numbers,
//! yes or no, text, bytes, each present or stated absent as its own case) are bound, and a limit's unsigned number is bound
//! as the signed number the database holds; every other kind is a typed refusal, so a statement carrying a kind nobody decided to bind is not sent.

use crate::refusal::Refusal;
use sea_query::Value;
use sqlx::postgres::{PgArguments, Postgres};
use sqlx::query::Query;


/// What an absent value would have been: the kind of column it is stated absent for, a closed set of the four kinds the
/// engine binds. An absence is its own case of `Param`, never an `Option` inside each kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Carrying {
    /// A yes or no column.
    Flag,
    /// A whole number column.
    Int,
    /// A text column.
    Text,
    /// A bytes column.
    Bytes,
}

/// One value of a statement, of a kind the engine binds, or its stated absence. It is plain data, so a statement waiting
/// to be sent can move between tasks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Param {
    /// A yes or no.
    Flag(bool),
    /// A whole number.
    Int(i64),
    /// Text.
    Text(String),
    /// Bytes.
    Bytes(Vec<u8>),
    /// A stated absence, of the kind of column it is stated for.
    Absent(Carrying),
}

impl Param {
    /// The value of a statement as a kind the engine binds.
    ///
    /// # Errors
    /// `ValueNotBound` for a kind the contract does not use; `ValueOutOfRange` for an unsigned number past what the
    /// database's integer holds.
    pub fn of(value: Value) -> Result<Self, Refusal> {
        match value {
            Value::Bool(Some(held)) => Ok(Self::Flag(held)),
            Value::Bool(None) => Ok(Self::Absent(Carrying::Flag)),
            Value::BigInt(Some(held)) => Ok(Self::Int(held)),
            Value::BigInt(None) => Ok(Self::Absent(Carrying::Int)),
            Value::String(Some(held)) => Ok(Self::Text(held)),
            Value::String(None) => Ok(Self::Absent(Carrying::Text)),
            Value::Bytes(Some(held)) => Ok(Self::Bytes(held)),
            Value::Bytes(None) => Ok(Self::Absent(Carrying::Bytes)),
            Value::BigUnsigned(Some(held)) => i64::try_from(held).map(Self::Int).map_err(|_beyond| Refusal::ValueOutOfRange),
            Value::BigUnsigned(None) => Ok(Self::Absent(Carrying::Int)),
            Value::TinyInt(_)
            | Value::SmallInt(_)
            | Value::Int(_)
            | Value::TinyUnsigned(_)
            | Value::SmallUnsigned(_)
            | Value::Unsigned(_)
            | Value::Float(_)
            | Value::Double(_)
            | Value::Enum(_)
            | Value::Char(_) => Err(Refusal::ValueNotBound),
        }
    }

    /// The value as a statement sea-query builds carries it: the inverse of `of`, so a value put on a sheet goes into the built insert
    /// and comes out of its build as the same `Param` (`Sheet::joined`).
    #[must_use]
    pub fn value(&self) -> Value {
        match self {
            Self::Flag(held) => Value::Bool(Some(*held)),
            Self::Int(held) => Value::BigInt(Some(*held)),
            Self::Text(held) => Value::String(Some(held.clone())),
            Self::Bytes(held) => Value::Bytes(Some(held.clone())),
            Self::Absent(Carrying::Flag) => Value::Bool(None),
            Self::Absent(Carrying::Int) => Value::BigInt(None),
            Self::Absent(Carrying::Text) => Value::String(None),
            Self::Absent(Carrying::Bytes) => Value::Bytes(None),
        }
    }

    /// Bind the value to a statement.
    pub fn bind(self, query: Query<'_, Postgres, PgArguments>) -> Query<'_, Postgres, PgArguments> {
        match self {
            Self::Flag(held) => query.bind(held),
            Self::Int(held) => query.bind(held),
            Self::Text(held) => query.bind(held),
            Self::Bytes(held) => query.bind(held),
            Self::Absent(Carrying::Flag) => query.bind(None::<bool>),
            Self::Absent(Carrying::Int) => query.bind(None::<i64>),
            Self::Absent(Carrying::Text) => query.bind(None::<String>),
            Self::Absent(Carrying::Bytes) => query.bind(None::<Vec<u8>>),
        }
    }
}
