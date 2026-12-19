//! Whether the stored holding rows are the ones the paths make.

use super::grouped::Grouped;
use super::holding_check::HoldingCheck;
use super::rows::Rows;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use record::value::HoldingRow;

impl Rows {
    /// Whether the holding rows stored for a unit's version are the ones its transaction's paths make.
    pub(super) fn holdings_agree(&self, tx: Uuid, unit: Uuid) -> Result<bool, Refusal> {
        match self.holding_check {
            HoldingCheck::Rebuilt => return Ok(true),
            HoldingCheck::Stored => {}
        }
        let mut stored = self.holdings.under(&(tx, unit))?.to_vec();
        stored.sort_by_key(HoldingRow::<Read>::line);
        Ok(stored.as_slice() == self.derived.under(&(tx, unit))?)
    }
}
