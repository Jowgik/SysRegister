//! The rows one transaction makes of one unit.

use super::change::Change;
use crate::fact::{FactRow, Statement};
use crate::line::Lines;
use crate::refusal::Refusal;
use crate::start::{Start, Under};
use crate::value::{HoldingRow, Holdings};
use base::id::Uuid;
use base::mark::Lent;

/// The rows one transaction makes of one started unit, in one order: the facts, then the holdings its paths changed. Made only by the
/// unit's start, by `Changes::of` from the unit's `Start`, or by `VersionRow::changes` from a stored version, each naming the wall, the unit and the transaction once, so no row
/// of another wall, unit or transaction can be in it, and no row is made outside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changes<M = Lent> {
    pub(super) wall: Uuid,
    pub(super) unit: Uuid,
    pub(super) tx: Uuid,
    pub(super) under: Under,
    pub(super) changes: Vec<Change<M>>,
}

impl Changes {
    /// The rows of the transaction `tx` of `wall` (the ids of the transaction's own header, which the act holds) for the unit
    /// `start` names, numbering the facts from `lines`: the facts it states and the holdings its paths changed, which are
    /// `holdings`' rows for the unit, each made from the nets of the paths and by nothing else. A unit changed by nothing is no
    /// change (rule 1: nothing changes without a change).
    ///
    /// # Errors
    /// `FactAttributeRepeated` when two facts state one attribute; `RowForeign` when `wall` or the holdings are of another
    /// wall than the unit, or the holdings are of another transaction; `VersionWithoutChange` when there is neither a fact
    /// nor a holding row; `LineOverflow`.
    pub fn of<N>(unit: &Start<N>, wall: Uuid, tx: Uuid, lines: &mut Lines, facts: &[Statement], holdings: &Holdings) -> Result<Self, Refusal> {
        if wall != unit.wall() {
            return Err(Refusal::RowForeign);
        }
        if let (true, None) = (facts.is_empty(), holdings.rows_of(unit.unit())) {
            return Err(Refusal::VersionWithoutChange);
        }
        let facts = Statement::in_order(facts)?;
        Self::build(unit, tx, lines, &facts, holdings)
    }

    /// The rows of `facts` and of `holdings` for `unit`.
    pub(crate) fn build<N>(unit: &Start<N>, tx: Uuid, lines: &mut Lines, facts: &[Statement], holdings: &Holdings) -> Result<Self, Refusal> {
        if holdings.wall() != unit.wall() || holdings.tx() != tx {
            return Err(Refusal::RowForeign);
        }
        let mut changes = Vec::new();
        for statement in facts {
            changes.push(Change::Fact(FactRow::recorded(unit.wall(), unit.unit(), tx, lines.fact()?, statement)));
        }
        if let Some(rows) = holdings.rows_of(unit.unit()) {
            changes.extend(rows.iter().cloned().map(Change::Holding));
        }
        Ok(Self { wall: unit.wall(), unit: unit.unit(), tx, under: unit.under().clone(), changes })
    }
}

impl<M> Changes<M> {
    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The unit.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// The transaction.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The fact rows and the holding rows, apart.
    #[must_use]
    pub fn into_rows(self) -> (Vec<FactRow<M>>, Vec<HoldingRow<M>>) {
        let mut facts = Vec::new();
        let mut holdings = Vec::new();
        for change in self.changes {
            match change {
                Change::Fact(fact) => facts.push(fact),
                Change::Holding(holding) => holdings.push(holding),
            }
        }
        (facts, holdings)
    }
}
