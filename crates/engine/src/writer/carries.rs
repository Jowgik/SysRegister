//! Puts the kind version an act carries in force.

use super::applying::Applying;
use super::decided::Carries;
use crate::cause::Cause;
use crate::command::Content;
use crate::kind_rules::act_plan::{DataStep, Leaving};
use crate::kind_rules::ending::KindEnd;
use crate::kind_rules::kinds::JudgedUnder;
use crate::memory::Memory;
use base::id::Uuid;

impl Applying {
    /// The kinds the wall holds once the act applies, when the act's action carries a kind version or takes a step of a kind's end, none
    /// when it does neither. The
    /// version passes the declaration door first (JG056), the act's own fact declarations counted: `carry` takes only a `Carried`,
    /// made only through its doors, so no kind is put in force past it. The one door for the project's declaring act, a wall's move and the
    /// founding act alike.
    pub(super) fn carried_kinds(memory: &Memory, agent: Uuid, reading: Option<crate::kind_rules::carried::Carried>, content: &Content, time: i64, sealer: &ed25519_dalek::VerifyingKey) -> Result<Carries, Cause> {
        let carried = match reading {
            None => Carries::Nothing,
            // The wall a move is judged against is the wall as the act's own data step leaves it (`Leaving`): the act's changes bring
            // units to the version, or put them out of it, in the same act as the move. The units they change are judged by the rules of
            // the version moved to with the act's own agent, `agent`; every other unit stays under the rules it was made under.
            // The kinds asked are the memory's own, so its kept counts answer.
            Some(read) => JudgedUnder::InForce(memory.kinds()).carry(&read, content.transaction(), time, &DataStep::of(agent, content.changes()), &Leaving::by(memory, content.changes()), sealer).map(Carries::Kinds).map_err(Cause::Kind)?,
        };
        // A step of a kind's end is judged and counted at the act's own recorded time, after the version the act carries, if any.
        match KindEnd::read(content.action_facts()).map_err(Cause::Kind)? {
            None => Ok(carried),
            Some(end) => {
                let after = carried.judged_under(memory.kinds()).kinds().ending(&end, time)?;
                Ok(Carries::Kinds(after))
            }
        }
    }
}
