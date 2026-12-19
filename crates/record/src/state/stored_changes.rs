//! The rows read back of one stored version.

use super::change::Change;
use super::changes::Changes;
use super::version_row::VersionRow;
use crate::refusal::Refusal;
use crate::start::Under;
use crate::version;
use base::id::Uuid;
use base::mark::Lent;

/// The rows a stored version's transaction made of its unit, parsed against the version (`VersionRow::changes`) and not yet
/// given what the unit is realized under: the start row holds that once, and a version's leaf commits to it, so these rows make
/// no version until `under` gives it. The one way stored rows become `Changes`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stored<M = Lent> {
    wall: Uuid,
    unit: Uuid,
    tx: Uuid,
    changes: Vec<Change<M>>,
}

impl<M> Stored<M> {
    /// The rows as the changes of a unit realized `under`, the kind and version its start row holds.
    #[must_use]
    pub fn under(self, under: &Under) -> Changes<M> {
        Changes { wall: self.wall, unit: self.unit, tx: self.tx, under: under.clone(), changes: self.changes }
    }
}

impl<M> VersionRow<M> {
    /// The rows the database holds of this stored version's transaction for its unit: outside data, parsed here and nowhere
    /// else, against the wall, the unit and the transaction the version names, so no caller names them. They are no
    /// `Changes` until the kind the unit's start row holds is given (`Stored::under`), which the unit's first leaf commits to.
    ///
    /// # Errors
    /// `VersionWithoutChange` when there is none and the version is not the unit's first (a start states no fact and holds no value
    /// when its transaction gives it none, as `Start::begin` admits: "The core sets no minimum count of facts",
    /// founder-rulings.md#atoms-and-units); `RowForeign` when a row is of another wall, unit or transaction.
    pub fn changes(&self, changes: Vec<Change<M>>) -> Result<Stored<M>, Refusal> {
        if changes.is_empty() && self.version != version::FIRST {
            return Err(Refusal::VersionWithoutChange);
        }
        if changes.iter().any(|change| !change.belongs_to(self.wall, self.unit, self.tx)) {
            return Err(Refusal::RowForeign);
        }
        Ok(Stored { wall: self.wall, unit: self.unit, tx: self.tx, changes })
    }
}
