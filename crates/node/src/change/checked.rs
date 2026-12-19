//! The check of a new change's sequence against where its member stood.

use super::numbered::Numbered;
use super::step::Step;
use crate::member::Member;
use crate::refusal::Refusal;
use crate::roster::Stood;
use base::id::Uuid;

impl Numbered {
    /// A change numbered by the roster for a new row: `sequence` held to the next run of its (node, member), which `stood`
    /// gives. The write path's door: no new change carries a run out of sequence.
    ///
    /// # Errors
    /// `MembershipsOutOfStep` when `sequence` is not the next run of its (node, member); `CountOverflow` when it has no next.
    pub fn checked(member: Member, node: Uuid, step: Step, sequence: i64, place: i64, count_after: i64, stood: Stood) -> Result<Self, Refusal> {
        if sequence != stood.next()? {
            return Err(Refusal::MembershipsOutOfStep);
        }
        Ok(Self { member, node, step, sequence, place, count_after })
    }
}
