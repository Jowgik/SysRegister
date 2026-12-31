//! Reads the second factor an act's body names.

use crate::refusal::Refusal;
use crate::wire::act::Act;
use crate::wire::factor::Factor;
use crate::wire::factor::body::FactorBody;
use crate::wire::factor::second::Second;
use base::id::Uuid;

impl Act {
    /// The second factor a body names, or none.
    ///
    /// # Errors
    /// The refusal of the factor's hash (`Factor::hash`) or of its proof (`ProofBody::received`).
    pub fn second(factor: Option<FactorBody>, wall: Uuid, platform: Uuid) -> Result<Second, Refusal> {
        Ok(match factor {
            Some(given) => Second::Given(Box::new(Factor { at: given.at, received: given.proof.received(platform, Factor::hash(wall, given.at)?)? })),
            None => Second::Absent,
        })
    }
}
