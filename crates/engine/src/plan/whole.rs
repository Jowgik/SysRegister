//! The plan of one applied command.

use crate::declaration::Declarations;
use crate::declaration::fact::CheckedFact;
use crate::keyed::Keyed;
use node::link::Linked;
use record::fact::FactRow;
use record::start::Start;
use record::state::{Version, VersionRow};
use record::value::HoldingRow;
use transaction::Transaction;

// The nodes a plan finds in memory are read back (`base::mark::Read`); the rows the plan makes are lent.

/// Every row of one applied command, checked.
#[derive(Debug, Clone)]
pub struct Plan {
    pub(super) transaction: Transaction<crate::cause::Cause, base::mark::Lent>,
    pub(super) starts: Vec<Start>,
    pub(super) facts: Vec<FactRow>,
    pub(super) holdings: Vec<HoldingRow>,
    pub(super) versions: Vec<VersionRow>,
    pub(super) held: Vec<Version>,
    pub(super) declared: Declarations,
    pub(super) keyed: Keyed,
    pub(super) linked: Linked<CheckedFact>,
}

impl Plan {
    /// The act's transaction, applied.
    #[must_use]
    pub(crate) const fn transaction(&self) -> &Transaction<crate::cause::Cause, base::mark::Lent> {
        &self.transaction
    }

    /// The version each unit the act started or changed now has, ordered by unit and version.
    #[must_use]
    pub(crate) fn versions(&self) -> &[VersionRow] {
        &self.versions
    }

    /// The memberships the act's request asked, decided, and the nodes it began.
    #[must_use]
    pub(crate) const fn linked(&self) -> &Linked<CheckedFact> {
        &self.linked
    }
}
