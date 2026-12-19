//! Recomputes a unit's version from its stored rows.

use super::grouped::Grouped;
use super::recomputed::Recomputed;
use super::rows::Rows;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use record::refusal::Refusal as RecordRefusal;
use record::state::Change;
use record::state::{Before, VersionRow};
use record::version;
use seal::table::Table as SealTable;
use seal::verify::Observed;

impl Rows {
    /// The facts a unit's version of one transaction recorded, then the holdings its paths make, as `plan` listed them. The
    /// holdings are the ones the paths derive (`derive_holdings`), never the stored rows, which are compared with them.
    fn changes(&self, tx: Uuid, unit: Uuid) -> Result<Vec<Change<Read>>, Refusal> {
        let facts = self.facts.under(&(tx, unit))?.iter().cloned().map(Change::Fact);
        let holdings = self.derived.under(&(tx, unit))?.iter().cloned().map(Change::Holding);
        Ok(facts.chain(holdings).collect())
    }

    /// One version as the rows recompute it, told to the commit `seen` it is sealed in: what `version_of` gives, and that the
    /// version's holdings do not agree with its transaction's holding rows when they do not.
    pub(super) fn version_into(&self, row: &VersionRow<Read>, seen: &mut Observed<Refusal>) -> Result<Recomputed, Refusal> {
        if !self.holdings_agree(row.tx(), row.unit())? {
            seen.differs(SealTable::UnitVersions);
        }
        let recomputed = self.version_of(row)?;
        recomputed.clone().tell(SealTable::UnitVersions, row.leaf(), seen);
        Ok(recomputed)
    }

    /// One version as the rows recompute it: the formula over the version before it as stored, the facts of its own
    /// transaction and the holdings its paths make. The first version has none before it. A later version whose predecessor is gone
    /// cannot be recomputed (`Unanchored`): it is named unverifiable, and the missing predecessor removed. Nothing is told to a
    /// commit here: a version of a transaction no block names is recomputed for the wall root's tree alone (`observed`), and the
    /// transaction is named unsealed whole.
    pub(super) fn version_of(&self, row: &VersionRow<Read>) -> Result<Recomputed, Refusal> {
        let before = row.version().checked_sub(1).and_then(|number| self.by_unit.get(&(row.unit(), number)));
        let last = match before {
            Some(was) => Before::After(was),
            None if row.version() == version::FIRST => Before::First,
            None => return Ok(Recomputed::Unanchored),
        };
        if let Some(refusal) = self.derived_refused.get(&row.tx()) {
            return Ok(Recomputed::refused(Refusal::Record(refusal.clone())));
        }
        let changes = self.changes(row.tx(), row.unit())?;
        // The version row stands and states its leaf; the fact and holding rows of its transaction are what it changed. When
        // those rows no longer make a change of it (a fact or holding row removed or changed outside the engine), the version's
        // content is not what was sealed: the row differs, named changed. A refusal of the rebuilt version itself stays the
        // row's own refusal with its code.
        let Some(under) = self.unders.get(&row.unit()) else {
            return Ok(Recomputed::Refused(Refusal::Record(RecordRefusal::UnitUnknown)));
        };
        Ok(match row.changes(changes) {
            Err(_rows_no_longer_a_change) => Recomputed::Differs,
            Ok(rows) => match row.remade(last, &rows.under(under)) {
                Ok(made) => {
                    if made.version() == row.version() {
                        Recomputed::To(made.leaf())
                    } else {
                        Recomputed::Refused(Refusal::StoredVersionNumberDiffers)
                    }
                }
                Err(refusal) => Recomputed::refused(Refusal::Record(refusal)),
            },
        })
    }
}
