//! Names the units that block a move.

use crate::cause::Cause;
use crate::command::Content;
use crate::kind_rules::act_plan::Leaving;
use crate::kind_rules::carried::Carried;
use crate::kind_rules::refusal::Rule as KindRule;
use crate::memory::Memory;
use crate::refusal::Refusal;
use base::id::Uuid;

impl Memory {
    /// The units and nodes a refusal of `content` names: for a move refused as `MoveBreaksUnit`, every one that blocks it, read from
    /// this memory as the refused move left it (a refused act changes none), judged as the act at its time `time`; for every other
    /// refusal none.
    pub(super) fn blockers_named(&self, content: &Content, cause: Cause, time: i64) -> Result<Vec<crate::kind_rules::suggest::Suggestion>, Refusal> {
        if cause != Cause::Kind(KindRule::MoveBreaksUnit) {
            return Ok(Vec::new());
        }
        // The act was refused `MoveBreaksUnit`, which only a version the door passed gets, so the same read passes again; a refusal of
        // the door here is shown as the door gave it, and an action that carries no version is `CarriedVersionAbsent`.
        match content.carried_in(self).map_err(Refusal::Carry)? {
            Some(carried) => self.kinds().suggesting(&carried, content.transaction(), time, &Leaving::by(self, content.changes())).map_err(Refusal::Kind),
            None => Err(Refusal::CarriedVersionAbsent),
        }
    }

    /// The units and nodes that block the move `carried`, read from this memory: the one reading of `kind_rules::judge::blocking` the
    /// writer's turn answers with, as the act `tx` at its time `time`.
    pub(super) fn blockers_of(&self, carried: &Carried, tx: Uuid, time: i64) -> Result<Vec<Uuid>, Refusal> {
        self.kinds().blocking(carried, tx, time, self).map_err(Refusal::Kind)
    }
}
