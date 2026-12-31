//! The hash a deploy's proof signs.

use super::asked::Deploy;
use super::target::Target;
use base::id::Uuid;
use contract::wire::Asked;

impl Deploy {
    /// The hash the proof of a deploy signs for `wall` (the project or the wall moved): the read tag, what is asked and the environment.
    ///
    /// # Errors
    /// The abstract unit's refusal when the leaf cannot be made.
    pub fn asked(wall: Uuid, target: &Target) -> Result<[u8; 32], base::refusal::Refusal> {
        Asked::Deploy.named(wall, target.word())
    }
}
