//! One thing a version records as changed.

use super::version_row::VersionRow;
use crate::fact::FactRow;
use crate::value::HoldingRow;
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
    /// Whether the change is of the wall, the unit and the transaction `version` names.
    pub(super) fn belongs_to<N>(&self, version: &VersionRow<N>) -> bool {
        match self {
            Self::Fact(fact) => fact.wall() == version.wall && fact.unit() == version.unit && fact.tx() == version.tx,
            Self::Holding(holding) => holding.wall() == version.wall && holding.unit() == version.unit && holding.tx() == version.tx,
        }
    }
}
