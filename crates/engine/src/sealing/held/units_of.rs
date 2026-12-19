//! The units an act touches, as its rows state.

use crate::refusal::Refusal;
use crate::sealing::Rows;
use crate::sealing::grouped::Grouped;
use base::id::Uuid;
use base::mark::Read;
use node::member::Member;
use record::start::Start;
use record::state::VersionRow;
use std::collections::BTreeSet;

impl Rows {
    /// The units the act `tx` touches, as its rows state: the units it started, the units it made a version of, the units its
    /// paths leave and reach, and the units its memberships name.
    ///
    /// # Errors
    /// `GroupKeyUnexpected` for an act the groups were not seeded with (`seed_act`).
    pub(super) fn units_of(&self, tx: Uuid) -> Result<BTreeSet<Uuid>, Refusal> {
        let mut units = BTreeSet::new();
        units.extend(self.starts.under(&tx)?.iter().map(Start::<Read>::unit));
        units.extend(self.by_transaction.under(&tx)?.iter().map(VersionRow::<Read>::unit));
        for path in self.paths.under(&tx)? {
            let path = path.clone().into_path();
            let _from = units.insert(path.from());
            let _to = units.insert(path.to());
        }
        for change in self.memberships.under(&tx)? {
            if let Member::Record(unit) = change.member() {
                let _unit = units.insert(unit);
            }
        }
        Ok(units)
    }

    /// The act `tx`, a failing act the audit found, seeded in every group `units_of` reads: a row of it may carry a transaction
    /// no header names, and an act with no rows in a table is an empty group there.
    pub(super) fn seed_act(&mut self, tx: Uuid) {
        self.starts.seed(tx);
        self.by_transaction.seed(tx);
        self.paths.seed(tx);
        self.memberships.seed(tx);
    }
}
