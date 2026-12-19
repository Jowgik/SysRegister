//! Proves a claimed leaf under a head.

use super::claim::Claim;
use crate::refusal::Refusal;

impl<'a> Claim<'a> {
    /// The sealing block held under the head numbered `head` in `chain`, and the leaf proven in the sealing block.
    pub(super) fn proven<'c>(
        &self,
        chain: &'c seal::verify::Intact,
        head: i64,
        leaf: [u8; 32],
    ) -> Result<seal::verify::Included<'c>, Refusal> {
        let included = chain.included(self.sealing, head).map_err(Refusal::Seal)?;
        included.proves(&self.table, leaf, self.proof).map_err(Refusal::Seal)?;
        Ok(included)
    }
}
