//! Sends the writer a caller's commands.

use super::arrived::Arrived;
use super::door::Writer;
use super::message::{Control, Envelope, Pending};
use super::time::Arrival;
use crate::command::{Command, Sent};
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use std::sync::Arc;
use tokio::sync::oneshot;
use trigger::key::PublicKey;

impl Writer {
    /// Send one command and wait for its outcome. Commands of all callers are applied one at a time, in the order they
    /// arrive.
    ///
    /// # Errors
    /// `WriterClosed` or `AnswerLost` when the writer is gone; otherwise the failure of the command: the database's or the
    /// clock's.
    pub async fn apply(&self, command: impl Into<Sent>) -> Result<Outcome, Refusal> {
        let heard = self.submit(command).await?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }

    /// Send one command and hand back where its answer will come, so a caller may stop waiting for it: the command is
    /// applied or refused all the same, and the writer's run counts the answer nobody heard (`close`).
    ///
    /// # Errors
    /// `WriterStopped` with the refusal the writer stopped on, or `WriterClosed` when its owner closed it.
    pub async fn submit(&self, command: impl Into<Sent>) -> Result<oneshot::Receiver<Result<Outcome, Refusal>>, Refusal> {
        let (answer, heard) = oneshot::channel();
        // The signature is checked here, in the caller's task, against the keys the writer last published: callers check in parallel,
        // and the writer's one line decides only the proven result (design.md E1, section 8).
        let ticket = self.time.ticket()?;
        let keys = Arc::clone(&self.origin.borrow());
        let command: Sent = command.into();
        let Arrived { command, checked } = command.arrived(&keys);
        self.running.inbox.send(Envelope::Command { command: Box::new(command), arrival: Box::new(Arrival::of(checked, ticket)), answer }).await.map_err(|_closed| self.running.gone())?;
        Ok(heard)
    }

    /// Apply `commands` as one batch of their own, in order, and wait for their outcomes: the replay of a stored wall gives the
    /// commands of one batch together (`recorded::Record::check`).
    ///
    /// # Errors
    /// `WriterClosed` or `AnswerLost` when the writer is gone; otherwise the first failure of a command.
    pub(crate) async fn apply_together(&self, commands: Vec<Sent>) -> Result<Vec<Outcome>, Refusal> {
        let mut pending = Vec::with_capacity(commands.len());
        let mut heard = Vec::with_capacity(commands.len());
        for command in commands {
            let (answer, waiting) = oneshot::channel();
            pending.push(Pending { command, arrival: Arrival::none(), answer });
            heard.push(waiting);
        }
        self.running.inbox.send(Envelope::Control(Control::Together { commands: pending })).await.map_err(|_closed| self.running.gone())?;
        let mut outcomes = Vec::with_capacity(heard.len());
        for waiting in heard {
            outcomes.push(waiting.await.map_err(|_lost| Refusal::AnswerLost)??);
        }
        Ok(outcomes)
    }

    /// The wall's founding: its first origin key is written and the founding act is applied, in one database transaction. Only
    /// the engine founds a wall (`Walls::found`).
    pub(crate) async fn found_with(&self, first: PublicKey, founding: Command) -> Result<Outcome, Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox
            .send(Envelope::Control(Control::Founding { first: Box::new(first), founding: Box::new(founding), answer }))
            .await
            .map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }
}
