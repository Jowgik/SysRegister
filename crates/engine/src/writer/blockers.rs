//! Names the units that block a move.

use super::decided::Decided;
use super::recording::Recording;
use super::withheld::Withholding;
use super::written::Written;
use crate::cause::Cause;
use crate::command::Command;
use crate::kind_rules::act_plan::{DataStep, Leaving};
use crate::kind_rules::carried::Carried;
use crate::kind_rules::ending::EndRefusal;
use crate::kind_rules::kinds::JudgedUnder;
use crate::kind_rules::suggest::Suggestion;
use crate::memory::Memory;
use crate::outcome::{Named, Outcome};
use crate::refusal::Refusal;
use base::id::Uuid;

impl Memory {
    /// The units and nodes the refusal `decided` of the ask of `command` by `agent` names, read once, in the turn that refuses it, to be recorded with
    /// it: every answer after reads its record (`Named::recorded`). None for an act that applied, and none for a refusal replayed as it was
    /// recorded before its units were.
    ///
    /// # Errors
    /// The refusals of `blockers_named`: the wall is as the refusal found it, so each is a failure.
    pub(super) fn refusal_names(&self, agent: Uuid, command: &Command, decided: &Decided, time: i64, recording: &Recording) -> Result<Vec<Suggestion>, Refusal> {
        match (decided, recording) {
            (Decided::Refused(transaction, _decision), Recording::Units) => match transaction.header().outcome() {
                transaction::outcome::Outcome::<Cause>::Refused(cause) => self.blockers_named(agent, command, &cause, time),
                transaction::outcome::Outcome::<Cause>::Applied => Ok(Vec::new()),
            },
            (Decided::Refused(..), Recording::Unrecorded) | (Decided::Applied(..), Recording::Units | Recording::Unrecorded) => Ok(Vec::new()),
        }
    }

    /// What the ask of `command` left behind, `written`, as it is answered. An act's outcome is as its record holds it, a first refusal's
    /// units among it. A repeat's row holds no unit (Decided 2026-11-14b, B), so a repeat names what blocks its own ask as the wall stands
    /// when it is answered, or, when the wall has changed so that another rule refuses the move before any unit is judged, the units its first
    /// refusal was recorded with. A repeat is of its agent's own refusal, so its agent is the first refusal's.
    ///
    /// # Errors
    /// The refusals of `blockers_named` for a repeat this turn decided: the wall is as the refusal found it, so each is a failure;
    /// `StoredTriggerGone` when memory does not hold the first refusal's trigger; `ActWithoutAction` when the audit vouches for no
    /// outcome of the first refusal.
    pub(super) fn answered(&self, command: &Command, written: Written) -> Result<Written, Refusal> {
        match written {
            Written::Rows { outcome: Outcome::Repeated(done), commit, last } => {
                let blockers = self.blockers_named(self.acted_by(done.first())?, command, &done.cause(), done.time())?;
                Ok(Written::Rows { outcome: Outcome::Repeated(done.naming(blockers)), commit, last })
            }
            Written::Nothing(Outcome::Repeated(done)) => match self.blockers_named(self.acted_by(done.first())?, command, &done.cause(), done.time()) {
                Ok(blockers) => Ok(Written::Nothing(Outcome::Repeated(done.naming(blockers)))),
                // Acts since the repeat may have changed the wall (it holds the version now, or ended a fact the version names), so the move
                // is refused today by another rule before any unit is judged: the ask keeps its recorded outcome
                // (founder-rulings.md#trigger-and-action, "a retry of the same command returns its recorded outcome"). Its row holds no
                // unit, so it names those the first refusal, which records it in full, was recorded with (design.md 4.7: "the refusal
                // names each one"); a first refusal recorded before its units were holds none, and the answer says so.
                Err(Refusal::Kind(_) | Refusal::Carry(_)) => {
                    let recorded = self.used().refusal_of(done.first())?.suggestions().to_vec();
                    Ok(Written::Nothing(Outcome::Repeated(done.naming(recorded))))
                }
                Err(failure) => Err(failure),
            },
            recorded @ (Written::Rows { outcome: Outcome::Applied(_) | Outcome::Refused(_) | Outcome::Unproven(_), commit: _, last: _ }
            | Written::Nothing(Outcome::Applied(_) | Outcome::Refused(_) | Outcome::Unproven(_))) => Ok(recorded),
        }
    }

    /// The units and nodes a refusal of `command` names: for a move refused as `MoveBreaksUnit`, every one that blocks it, read from
    /// this memory as the wall stands now (a refused act changes none), judged as the act at its time `time`, no sensitive state among
    /// them (`Withholding`), a unit its data step brings judged with `agent`, which signs the act; for an act refused as `KindRetired`, each
    /// one of a retired kind the act starts or changes (`retired_in`), its call expanded as the act was decided; for every other refusal none.
    fn blockers_named(&self, agent: Uuid, command: &Command, cause: &Cause, time: i64) -> Result<Vec<Suggestion>, Refusal> {
        let content = command.content();
        if !Named::asked_of(cause) {
            return Ok(Vec::new());
        }
        if *cause == Cause::Ended(EndRefusal::KindRetired) {
            // A call the wall can no longer expand is refused by its own rule, as `answered` reads it.
            let expanded = content.expanded(self.kinds(), time).map_err(Refusal::Carry)?;
            return self.retired_in(command, &expanded, time).map_err(Refusal::Carry);
        }
        // The act was refused `MoveBreaksUnit`, which only a version the door passed gets, so in the turn that refused it the same read
        // passes again; a refusal of the door here is given as the door gave it, and an action that carries no version is
        // `CarriedVersionAbsent`.
        match content.carried_in(self).map_err(Refusal::Carry)? {
            Some(carried) => {
                let blocking = JudgedUnder::InForce(self.kinds()).suggesting(&carried, content.transaction(), time, &DataStep::of(agent, content.changes()), &Leaving::by(self, content.changes())).map_err(Refusal::Kind)?;
                let row = carried.row(self.kinds().wall(), content.transaction());
                let withholding = Withholding::of(self, row.held());
                blocking.iter().map(|suggestion| withholding.said(suggestion)).collect()
            }
            None => Err(Refusal::CarriedVersionAbsent),
        }
    }

    /// The units and nodes that block the move `carried`, read from this memory: the one reading of `kind_rules::judge::blocking` the
    /// writer's turn answers with, as the act `tx` at its time `time`.
    pub(super) fn blockers_of(&self, carried: &Carried, tx: Uuid, time: i64) -> Result<Vec<Uuid>, Refusal> {
        JudgedUnder::InForce(self.kinds()).blocking(carried, tx, time, self).map_err(Refusal::Kind)
    }
}
