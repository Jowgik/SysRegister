//! A fact as it is stored.

use super::stance::Stance;
use super::statement::Statement;
use crate::line;
use crate::refusal::Refusal;
use crate::start::Start;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::{Lent, Read};
use std::marker::PhantomData;

/// A fact stored: what one transaction states or takes back about one unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactRow<M = Lent> {
    wall: Uuid,
    unit: Uuid,
    tx: Uuid,
    line: i64,
    attribute: Uuid,
    value: FactValue,
    stance: Stance,
    mark: PhantomData<M>,
}

impl FactRow<Read> {
    /// A fact row read back from the store, its value already decoded by `FactValue::decode` and its stance by
    /// `Stance::from_asserted`: the line through its own parser.
    ///
    /// # Errors
    /// `LineBelowOne` when the stored line is below 1.
    pub fn stored(wall: Uuid, unit: Uuid, tx: Uuid, line: i64, attribute: Uuid, value: FactValue, stance: Stance) -> Result<Self, Refusal> {
        Ok(Self { wall, unit, tx, line: line::parse(line)?, attribute, value, stance, mark: PhantomData })
    }
}

impl FactRow {
    /// The row for `statement` as `tx` states it at `line` about the unit `start` begins: made only inside the crate, by the
    /// changes of a unit, its wall and its id the start's own.
    pub(crate) fn recorded<N>(start: &Start<N>, tx: Uuid, line: i64, statement: &Statement) -> Self {
        Self { wall: start.wall(), unit: start.unit(), tx, line, attribute: statement.fact.attribute(), value: statement.fact.value().clone(), stance: statement.stance.clone(), mark: PhantomData }
    }

}

impl<M> FactRow<M> {
    /// The row as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub fn kept(&self) -> FactRow<Read> {
        FactRow { wall: self.wall, unit: self.unit, tx: self.tx, line: self.line, attribute: self.attribute, value: self.value.clone(), stance: self.stance.clone(), mark: PhantomData }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The unit the fact is about.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// The transaction.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The line within the transaction.
    #[must_use]
    pub const fn line(&self) -> i64 {
        self.line
    }

    /// The facts of a version in the one order its change lists them and its leaf is made over: by line, the order the change
    /// numbered them in. The store returns rows in no defined order (a row removed and put back returns in another place), so no
    /// reader takes the store's order (as `VersionRow::in_sealed_order`).
    pub fn in_sealed_order(rows: &mut [Self]) {
        rows.sort_by_key(Self::line);
    }

    /// The attribute.
    #[must_use]
    pub const fn attribute(&self) -> Uuid {
        self.attribute
    }

    /// The value.
    #[must_use]
    pub const fn value(&self) -> &FactValue {
        &self.value
    }

    /// Whether the fact is asserted or retracted.
    #[must_use]
    pub fn stance(&self) -> Stance {
        self.stance.clone()
    }
}
