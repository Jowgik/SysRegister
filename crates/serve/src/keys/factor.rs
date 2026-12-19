//! The reading of a second factor sent with a key act.

use crate::Front;
use contract::refusal::Refusal;
use contract::wire;

impl Front {
    /// The portal's word that a second factor was passed, read when one is sent (ADR 0005 section 2: not required; no act is refused
    /// for its absence or its age). The one read of every key act, the front's own and a client-signed live key's alike.
    ///
    /// # Errors
    /// The portal's proof's refusals, when a factor is sent and its proof does not hold.
    pub(crate) async fn factor_read(&self, second: wire::Second) -> Result<(), Refusal> {
        match second {
            wire::Second::Given(factor) => self.portal_proven(factor.received()).await,
            wire::Second::Absent => Ok(()),
        }
    }
}
