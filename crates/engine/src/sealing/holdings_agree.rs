//! Whether the stored holding rows are the ones the paths make.

use super::grouped::Grouped;
use super::holding_check::HoldingCheck;
use super::rows::Rows;
use crate::refusal::Refusal;
use base::mark::Read;
use record::state::VersionRow;
use record::value::HoldingRow;

impl Rows {
    /// Whether the holding rows stored for the unit's version `row` are the ones its transaction's paths make.
    pub(super) fn holdings_agree(&self, row: &VersionRow<Read>) -> Result<bool, Refusal> {
        match self.holding_check {
            HoldingCheck::Rebuilt => return Ok(true),
            HoldingCheck::Stored => {}
        }
        let mut stored = self.holdings.under(&(row.tx(), row.unit()))?.to_vec();
        stored.sort_by_key(HoldingRow::<Read>::line);
        Ok(stored.as_slice() == self.derived.under(&(row.tx(), row.unit()))?)
    }
}
