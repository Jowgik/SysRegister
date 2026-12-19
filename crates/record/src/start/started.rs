//! The beginning of a unit.

use super::born::Born;
use super::start_row::Start;
use crate::fact::Statement;
use crate::line::Lines;
use crate::refusal::Refusal;
use crate::state::Changes;
use crate::value::Holdings;
use base::id::Uuid;
use std::marker::PhantomData;

/// A start and the rows it made: the start row, and the facts its transaction stated and the holdings its paths gave, every one of the
/// start's wall, unit and transaction because the start made them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Started {
    start: Start,
    changes: Changes,
}

impl Started {
    /// The start.
    #[must_use]
    pub const fn start(&self) -> &Start {
        &self.start
    }

    /// The facts the start stated and the holdings its paths gave.
    #[must_use]
    pub const fn changes(&self) -> &Changes {
        &self.changes
    }

    /// The start and its rows, apart.
    #[must_use]
    pub fn into_parts(self) -> (Start, Changes) {
        (self.start, self.changes)
    }
}

impl Start {
    /// The start of `unit` in `wall` by the transaction `tx` (the ids of the transaction's own header, which the act holds), with
    /// the `facts` it states and the `holdings` the transaction's paths gave it, numbering its rows from `lines`. A start holds
    /// no line of value of its own: a unit's opening value is a path from a unit declared to owe, and its holding is the row
    /// `Holdings::of` made from the nets of the transaction's paths.
    ///
    /// # Errors
    /// `FactAttributeRepeated` when two facts state one attribute; `RowForeign` when the holdings are of another wall or
    /// transaction than `tx`; `LineOverflow`.
    pub fn begin(wall: Uuid, tx: Uuid, unit: Uuid, born: Born, lines: &mut Lines, facts: &[Statement], holdings: &Holdings) -> Result<Started, Refusal> {
        let Born { sides, under } = born;
        let facts = Statement::in_order(facts)?;
        let start = Self { wall, unit, tx, sides, under, mark: PhantomData };
        let changes = Changes::build(&start, tx, lines, &facts, holdings)?;
        Ok(Started { start, changes })
    }

}
