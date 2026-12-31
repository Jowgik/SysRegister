//! Stages the commands of one batch in its one sheet.

use super::applying::Applying;
use super::fault::Failed;
use super::message::Pending;
use super::precheck::Precheck;
use super::ticker::Ticker;
use super::time::Ticket;
use super::written::Written;
use crate::command::{Command, Sent, Started};
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::sealing::Commit;
use crate::sheet::Sheet;
use base::time::Last;

/// One batch decided and not yet sent (`Applying::staged`).
#[derive(Debug)]
pub struct Staged {
    /// Each command's outcome, in the batch's order.
    pub(super) done: Vec<Outcome>,
    /// The rows of the whole batch.
    pub(super) sheet: Sheet,
}

impl Applying {
    /// The commands of `batch` decided, in one sheet, the time read on the connection `writer` holds: each command's outcome, in
    /// order, and the sheet.
    ///
    /// # Errors
    /// The command that failed in the engine and its failure.
    pub(super) async fn staged(&mut self, batch: &[Pending]) -> Result<Staged, Failed> {
        let reading = match &self.ticker {
            Ticker::System(time) => {
                // The reading the batch's commands asked for before they were sent, or one asked here when none did: it is read ahead of
                // the decider (`Time`), one stream, never back.
                let asked = batch.iter().filter_map(|pending| match pending.arrival.ticket() {
                    Ticket::Asked(asked) => Some(asked),
                    Ticket::Unasked => None,
                });
                match asked.max() {
                    Some(asked) => time.reading(asked).await,
                    None => match time.ask() {
                        Ok(asked) => time.reading(asked).await,
                        Err(refused) => Err(refused),
                    },
                }
            }
            Ticker::Replay(acts) => acts.front().map(|act| act.time).ok_or(Refusal::ReplayExhausted),
        }
        .map_err(Failed::Batch)?;
        let mut sheet = Sheet::begin(self.wall, &self.keys, reading).await.map_err(Failed::Batch)?;
        let mut done: Vec<Outcome> = Vec::with_capacity(batch.len());
        let mut sealing: Vec<Commit> = Vec::with_capacity(batch.len());
        for (at, Pending { command, arrival, answer: _ }) in batch.iter().enumerate() {
            done.push(self.step(&mut sheet, command, arrival.checked(), &mut sealing).map_err(|failure| Failed::Command(at, failure))?);
        }
        // The value keys the batch drew are written to the key service's own database before the sheet is sent: a ciphertext
        // committed without its key could never open. A failure here drops the batch unsent.
        self.keys.persist(sheet.wrap()).await.map_err(Failed::Batch)?;
        self.close(&mut sheet, &sealing).map_err(Failed::Batch)?;
        Ok(Staged { done, sheet })
    }

    /// One command inside the batch's database transaction: decided from memory, written, kept in memory; its commit joins
    /// `sealing`, to be sealed at the batch's end.
    fn step(&mut self, sheet: &mut Sheet, arrived: &Sent, checked: &Precheck, sealing: &mut Vec<Commit>) -> Result<Outcome, Refusal> {
        // A written command is translated here, once, from its body, under the kinds in force at its place in the sequence, and its
        // ids are recorded with it; every other command is as it arrived. A body that does not translate is the answer, nothing written.
        // Only this parse makes the `Command` of a written act, so no step below can read the content of a body not yet parsed.
        let parsed = match arrived.parsed(self.memory.kinds()) {
            Ok(parsed) => parsed,
            Err(refusal) => return self.untranslated(sheet, arrived, checked, refusal),
        };
        self.step_command(sheet, &parsed, checked, sealing)
    }

    /// One command that holds its content, inside the batch's database transaction (`step`): the founding act is one, made in Rust.
    pub(super) fn step_command(&mut self, sheet: &mut Sheet, command: &Command, checked: &Precheck, sealing: &mut Vec<Commit>) -> Result<Outcome, Refusal> {
        let outcome = match self.write(sheet, command, checked)? {
            Written::Rows { outcome, commit, last } => {
                sealing.push(commit);
                self.last = Last::was(last)?;
                outcome
            }
            Written::Nothing(outcome) => outcome,
        };
        // An act a kind started has been started once: the kind counts it and its due time is not due again.
        if let Started::ByKind(initiated) = command.started()
            && !matches!(outcome, Outcome::Unproven(_))
        {
            self.timed = self.timed.fired(initiated.caused()).map_err(Refusal::from)?;
        }
        self.followed(sheet, command, &outcome, sealing)?;
        Ok(outcome)
    }
}
