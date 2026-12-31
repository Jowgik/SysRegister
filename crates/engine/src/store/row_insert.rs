//! The inserts of the rows a unit built.

use super::prepared::Prepared;
use crate::bind::Param;
use crate::refusal::Refusal;
use base::refusal::Refusal as UnitRefusal;
use store::stored::{self, Lends};

impl Prepared {
    /// The insert of a stored row, built by its unit.
    ///
    /// # Errors
    /// The unit's refusal when the row cannot be built into a statement, or a value that cannot be bound.
    pub(crate) fn row<S: Lends>(row: &S) -> Result<Self, Refusal> {
        Self::inserted(&row.insert()?)
    }

    /// The insert of rows a unit built, each tag's slot where the insert states it (`store::stored::Insert::slots`).
    ///
    /// # Errors
    /// `StatementTooWide` past `PARAMETERS` values; `ValueNotBound` or `ValueOutOfRange` for a value the contract does not bind.
    fn inserted(insert: &stored::Insert) -> Result<Self, Refusal> {
        if insert.values().len() > Self::PARAMETERS {
            return Err(Refusal::StatementTooWide);
        }
        let params = insert.values().iter().cloned().map(Param::of).collect::<Result<Vec<Param>, Refusal>>()?;
        Ok(Self { sql: insert.sql().to_owned(), params, slots: insert.slots().to_vec() })
    }

    /// The inserts of many rows of one unit, as many to a statement as its parameters allow: `PARAMETERS` over the unit's
    /// columns and the tag. The one width every batched insert of the engine takes.
    ///
    /// # Errors
    /// As `rows`.
    pub(crate) fn batched<S: Lends>(rows: &[S]) -> Result<Vec<Self>, Refusal> {
        let width = S::columns().len().checked_add(1).ok_or(Refusal::StatementTooWide)?;
        Self::rows(rows, Self::PARAMETERS.checked_div(width).ok_or(UnitRefusal::StatementMismatch)?)
    }

    /// The inserts of many rows of one unit, `per_statement` rows to a statement, each row tagged over the leaf its own insert
    /// would give (`Prepared::row`), so a reader that rebuilds the row's own insert finds the tag it checks.
    ///
    /// # Errors
    /// `StatementTooWide` past `PARAMETERS` values; the unit's refusal when a row cannot be built into a statement.
    pub(crate) fn rows<S: Lends>(rows: &[S], per_statement: usize) -> Result<Vec<Self>, Refusal> {
        let mut statements = Vec::new();
        for part in rows.chunks(std::num::NonZeroUsize::new(per_statement).ok_or(Refusal::StatementTooWide)?.get()) {
            statements.push(Self::inserted(&S::batch(part)?)?);
        }
        Ok(statements)
    }
}
