//! Reads an outcome from its cells.

use crate::stored::Cells;
use crate::transaction::names::Column;
use base::refusal::Refusal as UnitRefusal;
use transaction::outcome::{Outcome, Tag};
use transaction::refusal::Refusal;

impl Column {
    /// The outcome the cells hold: every outcome column is read, in its order, and the case is the one whose held columns
    /// (`held`) the row holds: none, or both.
    ///
    /// # Errors
    /// The abstract unit's `StoredNull` for a row that holds one of the two and not the other: no case holds that.
    pub(super) fn outcome_of(cells: &dyn Cells<Self>) -> Result<Outcome<(&[u8], i64)>, Refusal> {
        let (number, path) = (cells.int_or_absent(&Self::Refusal)?, cells.bytes_or_absent(&Self::RefusalPath)?);
        // Whether the row holds exactly the columns `case` holds (`held`), each other absent: read in the order of `OUTCOME`.
        let present = [number.is_some(), path.is_some()];
        let holds = |case: Tag| Self::outcome().iter().zip(present).all(|((column, _kind), stored)| Self::held(case.clone()).contains(column) == stored);
        if holds(Tag::Applied) {
            return Ok(Outcome::Applied);
        }
        if holds(Tag::Refused) {
            return Ok(Outcome::Refused((path.ok_or(Refusal::Unit(UnitRefusal::StoredNull))?, number.ok_or(Refusal::Unit(UnitRefusal::StoredNull))?)));
        }
        Err(Refusal::Unit(UnitRefusal::StoredNull))
    }
}
