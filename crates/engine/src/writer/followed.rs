//! Starts the acts that follow an applied act.

use super::applying::Applying;
use super::precheck::Precheck;
use super::ticker::Ticker;
use super::written::Written;
use crate::command::{Command, Started};
use crate::kind_rules::kinds::Life;
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::sealing::Commit;
use crate::sheet::Sheet;
use base::id::Uuid;
use base::time::Last;

impl Applying {
    /// The acts the reacting kinds start after an act that applied: each kind that follows a unit the act changed starts the
    /// act that follows, in the same batch, one database transaction with the act that caused it. An act a kind started starts
    /// none, and a writer that replays a record starts none: the record holds each act that followed, as a command of its own.
    pub(super) fn followed(&mut self, sheet: &mut Sheet, command: &Command, outcome: &Outcome, sealing: &mut Vec<Commit>) -> Result<(), Refusal> {
        if let Started::ByKind(_initiated) = command.started() {
            return Ok(());
        }
        if !matches!(self.ticker, Ticker::System(_)) {
            return Ok(());
        }
        let applied = match outcome {
            Outcome::Applied(applied) => applied,
            Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_) => return Ok(()),
        };
        let changed: Vec<Uuid> = applied.versions().iter().map(record::state::VersionRow::unit).collect();
        for firing in self.timed.reactions(applied.transaction(), &changed, applied.time(), &crate::opening::Opening::of(&self.memory, sheet.wrap()))? {
            // A trigger kind whose end has come starts nothing more (design.md 4.7).
            if let Life::Retired { .. } = self.memory.kinds().life(firing.caused().kind(), applied.time()) {
                continue;
            }
            let follow = firing.command(self.wall, self.memory.kinds())?;
            if let Written::Rows { commit, last, .. } = self.write(sheet, &follow, &Precheck::Whole)? {
                sealing.push(commit);
                self.last = Last::was(last)?;
            }
            self.timed = self.timed.fired(firing.caused()).map_err(Refusal::from)?;
        }
        Ok(())
    }
}
