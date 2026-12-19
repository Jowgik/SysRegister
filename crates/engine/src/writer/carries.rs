//! Puts the kind version an act carries in force.

use super::applying::Applying;
use super::decided::Carries;
use crate::cause::Cause;
use crate::command::Content;
use crate::kind_rules::act_plan::Leaving;
use crate::memory::Memory;

impl Applying {
    /// The kinds the wall holds once the act applies, when the act's action carries a kind version, none when it carries none. The
    /// version passes the declaration door first (JG056), the act's own fact declarations counted: `carry` takes only a `Carried`,
    /// made only through its doors, so no kind is put in force past it. The one door for the project's declaring act, a wall's move and the
    /// founding act alike.
    pub(super) fn carried_kinds(memory: &Memory, reading: Option<crate::kind_rules::carried::Carried>, content: &Content, time: i64, sealer: &ed25519_dalek::VerifyingKey) -> Result<Carries, Cause> {
        match reading {
            None => Ok(Carries::Nothing),
            // The wall a move is judged against is the wall as the act's own data step leaves it (`Leaving`): the act's changes bring
            // units to the version, or put them out of it, in the same act as the move.
            Some(read) => memory.kinds().carry(&read, content.transaction(), time, &Leaving::by(memory, content.changes()), sealer).map(Carries::Kinds).map_err(Cause::Kind),
        }
    }
}
