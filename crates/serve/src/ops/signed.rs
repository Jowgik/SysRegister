//! The reading of a signed operations request's proof.

use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::{self, Asked, ProofBody};
use trigger::claim::Received;

/// A signed operations request: the proof header parsed over the hash of the method, the target and the body's exact bytes.
///
/// # Errors
/// `BodyNotJson` for a proof header that is not JSON; the proof's refusals; the abstract unit's refusal of the hash.
pub(crate) fn signed_received(header: &[u8], wall: Uuid, asked: Asked, method: &str, target: &str, body: &[u8]) -> Result<Received, Refusal> {
    let parsed: ProofBody = wire::json(header)?;
    let hash = asked.request(wall, method, target, body)?;
    parsed.received(wall, hash)
}
