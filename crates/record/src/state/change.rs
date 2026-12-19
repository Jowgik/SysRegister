//! One thing a version records as changed.

use crate::fact::FactRow;
use crate::value::HoldingRow;
use base::id::Uuid;
use base::mark::Lent;

/// One thing a version records as changed: a fact or a holding a path changed, lent by the change that makes it or read back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change<M = Lent> {
    /// A fact asserted or retracted.
    Fact(FactRow<M>),
    /// A holding, changed by the paths of the transaction.
    Holding(HoldingRow<M>),
}

impl<M> Change<M> {
    pub(super) fn belongs_to(&self, wall: Uuid, unit: Uuid, tx: Uuid) -> bool {
        match self {
            Self::Fact(fact) => fact.wall() == wall && fact.unit() == unit && fact.tx() == tx,
            Self::Holding(holding) => holding.wall() == wall && holding.unit() == unit && holding.tx() == tx,
        }
    }
}
