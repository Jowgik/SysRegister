//! A typed read of one unit's table.

use crate::refusal::Refusal;
use crate::store::Prepared;
use sea_query::{DynIden, IntoIden};
use std::marker::PhantomData;
use store::stored::{Cell, Stored};

/// What one condition asks of a column.
#[derive(Debug, Clone)]
pub enum Test {
    /// The column equals the value.
    Equals(Cell),
    /// The column is below the value.
    Below(Cell),
    /// The column is above the value.
    Above(Cell),
    /// The column is at or below the value: the as-of bound of a row's act time, so a row written after the instant is not read.
    AtMost(Cell),
    /// The column equals one of the values.
    Among(Vec<Cell>),
    /// The column holds no value, as the row stated it absent.
    Absent,
    /// The column holds a value.
    Present,
}

/// One condition: a column of the unit's table, named by the unit's own column case when the condition is added (`Read::with`, which
/// takes only `S::Column`), and what it must hold.
#[derive(Debug, Clone)]
pub struct Condition {
    pub(super) column: DynIden,
    pub(super) test: Test,
}

/// The rows of the table of one unit `S` that meet every condition given, none given meaning every row of the wall. It is made
/// only by `Read::<S>::of`, which gives it the unit's table, and the conditions are added to it, each on a column of `S`.
/// It is read by `Walls::select::<S>` and `Walls::count::<S>`.
#[derive(Debug, Clone)]
pub struct Read<S> {
    pub(super) table: DynIden,
    pub(super) conditions: Vec<Condition>,
    unit: PhantomData<fn() -> S>,
}

impl<S: Stored> Read<S> {
    /// Every row of the table of `S`.
    ///
    /// # Errors
    /// `StatementNoTable` when the unit's table has no name.
    pub fn of() -> Result<Self, Refusal> {
        Ok(Self { table: Prepared::table_of::<S>()?, conditions: Vec::new(), unit: PhantomData })
    }

    /// Only the rows whose `column` equals `value`.
    #[must_use]
    pub fn equals(self, column: S::Column, value: Cell) -> Self {
        self.with(column, Test::Equals(value))
    }

    /// Only the rows whose `column` is below `value`.
    #[must_use]
    pub fn below(self, column: S::Column, value: Cell) -> Self {
        self.with(column, Test::Below(value))
    }

    /// Only the rows whose `column` is above `value`.
    #[must_use]
    pub fn above(self, column: S::Column, value: Cell) -> Self {
        self.with(column, Test::Above(value))
    }

    /// Only the rows whose `column` equals one of `values`.
    #[must_use]
    pub fn among(self, column: S::Column, values: Vec<Cell>) -> Self {
        self.with(column, Test::Among(values))
    }

    /// Only the rows whose `column` the row stated absent.
    #[must_use]
    pub fn absent(self, column: S::Column) -> Self {
        self.with(column, Test::Absent)
    }

    /// Only the rows whose `column` holds a value.
    #[must_use]
    pub fn present(self, column: S::Column) -> Self {
        self.with(column, Test::Present)
    }

    fn with(mut self, column: S::Column, test: Test) -> Self {
        self.conditions.push(Condition { column: column.into_iden(), test });
        self
    }

    /// This read held to the rows whose `column` is at or before `instant`, a time through its one parser.
    ///
    /// # Errors
    /// The abstract unit's `TimeBeforeEpoch` when `instant` is before 1970.
    pub(super) fn at_most(self, column: S::Column, instant: i64) -> Result<Self, Refusal> {
        Ok(self.with(column, Test::AtMost(Cell::Time(base::time::parse(instant)?))))
    }
}
