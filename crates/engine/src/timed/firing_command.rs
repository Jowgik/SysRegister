//! The command of a firing.

use crate::command::initiated::Initiated;
use crate::command::whole::Command;
use crate::kind_rules::kinds::{Held, WallKinds};
use crate::kind_rules::refusal::Rule as KindRule;
use crate::refusal::Refusal as EngineRefusal;
use crate::timed::firing::Firing;
use crate::timed::reading::Reading;
use crate::timed::refusal::Refusal;
use action::operation::Operation;
use base::fact::FactValue;
use base::id::Uuid;

impl Firing {
    /// The command of this firing: an act of the wall's automation agent, started by no key, that calls the kind's operation. The call
    /// hands the unit the firing fires on as the operation's unit parameter (a scheduled firing's due unit, a reacting firing's changed
    /// unit) and, for each fact parameter, the argument read from that unit's own fact. The command holds no change beside the call:
    /// the writer expands the call into what the operation's steps do on the unit. A firing on a unit that lacks a fact the call names
    /// calls with no fact arguments: it is refused for the missing fact (`Timed::admit`) and the refusal is recorded. Its trigger names
    /// the agent, the kind, its version and its cause; its reason is the kind's name. The call claims the grant of State, the one
    /// primitive its content uses, so a kind whose operation is not exactly one State step draws the refusal of an act that is not the
    /// kind's expansion.
    ///
    /// # Errors
    /// `CallOperationNotHeld` when `kinds` holds no operation of the call's name with one unit parameter, or the engine's refusal of
    /// the reason or of a name.
    pub(crate) fn command(&self, wall: Uuid, kinds: &WallKinds) -> Result<Command, EngineRefusal> {
        let parameter = match kinds.in_force(self.call.operation()) {
            Some(Held::Operation(held)) => {
                let mut units = held.body().unit_parameters();
                match (units.next(), units.next()) {
                    (Some((name, _kind)), None) => name,
                    (None, None | Some(..)) | (Some(..), Some(..)) => return Err(Refusal::CallOperationNotHeld.into()),
                }
            }
            Some(Held::Agent(_) | Held::Entity(_) | Held::Membership(_) | Held::Transaction(_) | Held::Trigger(_)) | None => return Err(Refusal::CallOperationNotHeld.into()),
        };
        let initiated = Initiated::of(wall, self.agent, self.caused.clone());
        let command = Command::new(initiated, self.caused.kind().to_owned(), Vec::new())?;
        // A firing on a unit that lacks a fact calls with no fact argument: `Timed::admit` reads the unit again and refuses it
        // `FactMissing` (`Timed::stands`), recorded.
        let arguments: Vec<(&str, FactValue)> = match &self.reading {
            Reading::Read(read) => read.iter().map(|(name, value)| (name.as_str(), value.clone())).collect(),
            Reading::Missing => Vec::new(),
        };
        Ok(command.calling_handing(self.call.operation(), self.call.version(), Operation::State, &arguments, &[(parameter, self.unit)]).map_err(KindRule::Unit)?)
    }
}
