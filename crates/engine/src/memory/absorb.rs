//! Takes an act's membership changes into the roster.

use super::whole::Memory;
use crate::refusal::Refusal;

impl Memory {
    /// Takes an act's membership changes into the roster before any of its rows is written: a change that does not follow
    /// what the roster holds refuses the act whole, with nothing written (core-rules.md, atomicity).
    ///
    /// # Errors
    /// `MembershipOfAnotherWall` for a change of another wall; `MembershipsOutOfStep` for one that does not follow the roster.
    pub fn absorb(&mut self, changes: &node::change::Changes) -> Result<(), Refusal> {
        Ok(self.roster.absorb(changes)?)
    }
}
