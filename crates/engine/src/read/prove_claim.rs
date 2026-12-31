//! Proves a claimed leaf under a head.

use super::claim::Claim;
use crate::refusal::Refusal;

impl Claim<'_> {
    /// The sealing block held under the head numbered `head` in `chain`, and the leaf proven in the sealing block. A claim is spent
    /// by its one proof.
    pub(super) fn proven(self, chain: &seal::verify::Intact, head: i64, leaf: [u8; 32]) -> Result<seal::verify::Included<'_>, Refusal> {
        let included = chain.included(self.sealing, head).map_err(Refusal::Seal)?;
        included.proves(&self.table, leaf, self.proof).map_err(Refusal::Seal)?;
        Ok(included)
    }
}
