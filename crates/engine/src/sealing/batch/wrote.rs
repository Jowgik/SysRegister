//! The rows a sheet holds, read back by their unit.

use crate::refusal::Refusal;
use crate::sealing::Hangs;
use crate::sheet::Sheet;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use store::stored::{Keep, Row as StoredRow};

impl Sheet {
    /// The rows of `S` this sheet holds under `keys`, read by the unit's own parser as the rows read back are: only the rows of the
    /// tables the commit's reach is made of are kept (`Sealing::kept`).
    ///
    /// # Errors
    /// `StatementMismatch` for a row type whose cells the writer does not keep; the unit's refusal of a row.
    pub(super) fn wrote<S: Hangs + 'static>(&self, keys: &[Uuid]) -> Result<Vec<S>, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        match S::REACH.keep() {
            Keep::Cells => {}
            Keep::Nothing => return Err(UnitRefusal::StatementMismatch.into()),
        }
        let table = S::sealed();
        let mut rows = Vec::new();
        for key in keys {
            for cells in self.kept(table.clone(), *key)? {
                rows.push(S::read(&StoredRow::of(S::columns(), cells))?);
            }
        }
        Ok(rows)
    }
}
