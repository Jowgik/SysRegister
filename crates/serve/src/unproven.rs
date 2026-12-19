//! The answer to a request whose proof no key proves.

use crate::reply::Reply;
use crate::request::Parsed;
use contract::refusal::Refusal;
use engine::outcome::Outcome;

impl Parsed {
    /// What a proof that no key proves is answered with: a signed command answers it as the writer does, with an unproven outcome, and
    /// every other request with the refusal.
    pub(crate) fn unproven(&self, refusal: trigger::refusal::Refusal) -> Result<Reply, Refusal> {
        if let Self::Acts { .. } = self {
            Ok(Reply::of_outcome(&Outcome::Unproven(refusal)))
        } else {
            Err(Refusal::Trigger(refusal))
        }
    }
}
