//! A claim admitted to the wall it names while its window is open.

use crate::claim_time::Made;
use crate::clock::now_micros;
use base::id::Uuid;
use contract::refusal::Refusal;
use trigger::claim::Claim;

/// How far a claim's time may stand from the front's, in microseconds (ADR 0005 section 5: at most 60 seconds old).
const CLAIM_WINDOW: u64 = 60_000_000;

/// The claim names this wall, and was made within 60 seconds of the front's time, by the time of its id (a version 7 id).
pub(crate) fn admitted(claim: &Claim, wall: Uuid) -> Result<(), Refusal> {
    if claim.wall() != wall {
        return Err(Refusal::Trigger(trigger::refusal::Refusal::ClaimOfAnotherWall));
    }
    if claim.made()?.abs_diff(now_micros()?) > CLAIM_WINDOW {
        return Err(Refusal::ClaimOutsideWindow);
    }
    Ok(())
}
