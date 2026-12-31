//! A claim admitted to the wall it names while its window is open.

use crate::claim_time::Made;
use crate::clock::now_micros;
use base::id::Uuid;
use base::limits::CLAIM_TIME_WINDOW;
use contract::refusal::Refusal;
use std::time::Duration;
use trigger::claim::Claim;

/// The claim names this wall, and was made within `CLAIM_TIME_WINDOW` of the front's time, by the time of its id (a version 7 id).
pub(crate) fn admitted(claim: &Claim, wall: Uuid) -> Result<(), Refusal> {
    if claim.wall() != wall {
        return Err(Refusal::Trigger(trigger::refusal::Refusal::ClaimOfAnotherWall));
    }
    if Duration::from_micros(claim.made()?.abs_diff(now_micros()?)) > CLAIM_TIME_WINDOW {
        return Err(Refusal::ClaimOutsideWindow);
    }
    Ok(())
}
