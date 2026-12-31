//! The loop of a wall's writer task.

use super::applying::Applying;
use super::fault::Faulted;
use super::heard::{Collecting, Unheard};
use super::looking::Looking;
use super::message::{Control, Envelope, Pending};
use super::pipe::{self, Woken};
use super::timer::Left;
#[cfg(feature = "hand-clock")]
use super::timer::Timer;
use super::waits::Wait;
use crate::refusal::Refusal;
use base::limits::WALL_BATCH_ACTS;
use std::collections::VecDeque;
use tokio::sync::mpsc;

impl Applying {
    /// The writer's task. It takes the commands waiting in its channel and decides them one after another from memory, a batch at a
    /// time, each batch staged whole in one sheet; a batch is sent on a connection of its own while the next is decided, as many at
    /// once as the pipe takes (`Pipe::takes`), and the batches commit in the order they were decided in (`pipe`). A change of the wall's
    /// origin keys and the other orders that are not commands are taken between batches, after every command that arrived before
    /// them, once no batch is in flight. A writer that stops before a commit commits nothing (the database transaction is rolled
    /// back with its connection). Once a minute, whether commands wait or not, the counts of unproven attempts no batch wrote are
    /// written (`strike`); a writer that stops writes them before it ends.
    pub(super) async fn run(mut self, mut commands: mpsc::Receiver<Envelope>) -> Result<u64, Refusal> {
        let mut waiting: VecDeque<Pending> = VecDeque::new();
        let mut control: Option<Control> = None;
        let served = self.serve(&mut commands, &mut waiting, &mut control).await;
        // A writer that stops on a refusal says so to every caller: the refusal is set before the inbox closes, so a caller whose
        // send fails reads it (`Running::gone`), and every command and order taken or still waiting is answered with it, none lost.
        if let Err(cause) = &served {
            let stopping = Refusal::WriterStopped(Box::new(self.stopped.get_or_init(|| cause.clone()).clone()));
            commands.close();
            // The batches that committed are answered with their outcomes; the callers of every batch sent and not answered, and of the one
            // that failed before it was sent, are told why the writer stopped, and retry by key (docs/design.md, section 11).
            self.released();
            let mut unanswered = self.pipe.unanswered();
            match std::mem::replace(&mut self.fault, Faulted::Clear) {
                Faulted::Clear => {}
                Faulted::Fault(held) => unanswered.extend(held.commands),
            }
            for Pending { command: _, arrival: _, answer } in unanswered {
                self.told(answer, Err(stopping.clone()));
            }
            for Pending { command: _, arrival: _, answer } in std::mem::take(&mut waiting) {
                self.told(answer, Err(stopping.clone()));
            }
            if let Some(order) = control.take() {
                self.refuse(order, &stopping);
            }
            // The inbox is closed, so this ends once every envelope sent before the close is taken.
            while let Some(envelope) = commands.recv().await {
                match envelope {
                    Envelope::Command { command: _, arrival: _, answer } => self.told(answer, Err(stopping.clone())),
                    Envelope::Control(order) => self.refuse(order, &stopping),
                    Envelope::Stop => {}
                }
            }
        }
        // The answers a failing run holds are given before it ends, and an order whose acts were never all answered is told so.
        self.answer();
        for Collecting { heard: _, outcomes: _, answer } in std::mem::take(&mut self.collecting) {
            self.told(answer, Err(Refusal::AnswerLost));
        }
        served.and(match self.unheard {
            Unheard::Counted(count) => Ok(count),
            Unheard::Beyond => Err(Refusal::UnheardBeyondCount),
        })
    }

    /// The loop of `run`: every order taken and answered until the writer stops.
    async fn serve(&mut self, commands: &mut mpsc::Receiver<Envelope>, waiting: &mut VecDeque<Pending>, control: &mut Option<Control>) -> Result<(), Refusal> {
        let mut stopping = false;
        let mut ticking = false;
        loop {
            self.pipe.collect()?;
            self.released();
            self.destroy_committed().await;
            self.answer();
            // A batch that failed in the engine, or a first batch in flight that did not commit: the writer ends what is in flight
            // and recovers before it decides more.
            match (&self.fault, self.pipe.lead()) {
                (Faulted::Clear, pipe::Lead::Going) => {}
                (Faulted::Clear, pipe::Lead::Failed) | (Faulted::Fault(..), pipe::Lead::Going | pipe::Lead::Failed) => {
                    self.finish(waiting).await?;
                    self.answer();
                    continue;
                }
            }
            let idle = self.pipe.idle();
            // The attempts of the minute are written in a transaction of their own, with no batch in flight; when none is written the
            // minute only begins again.
            let ended = self.timer.left() == Left::Ended;
            let held = ended && !self.attempts.is_empty();
            if ended && (idle || !held) {
                self.strike().await?;
            }
            // A writer that holds a scheduled kind looks at the wall's clock when no command has come for a tick: the acts that are
            // due are started by the writer itself, in a batch of their own, and no caller waits for their answers.
            if ticking && idle && self.looks() == Looking::ForDue && waiting.is_empty() && control.is_none() && !stopping {
                ticking = false;
                let due = self.due_now().await?;
                if !due.commands.is_empty() {
                    self.batch(due.commands, waiting).await?;
                    self.answer();
                }
                drop(due.heard);
            }
            while waiting.len() < WALL_BATCH_ACTS && !stopping && control.is_none() {
                match commands.try_recv() {
                    Ok(envelope) => Self::taken(envelope, waiting, control, &mut stopping),
                    Err(mpsc::error::TryRecvError::Disconnected) => stopping = true,
                    Err(mpsc::error::TryRecvError::Empty) => break,
                }
            }
            if !waiting.is_empty() && (!held || idle) && self.pipe.takes() && (self.solo == 0 || idle) {
                self.launch(waiting).await?;
                continue;
            }
            if waiting.is_empty() && idle {
                if let Some(order) = control.take() {
                    self.ordered(order, waiting).await?;
                } else {
                    if stopping {
                        break;
                    }
                    let next = match self.waits() {
                        Wait::For(left) => match tokio::time::timeout(left, commands.recv()).await {
                            Ok(next) => next,
                            // The minute or the tick ended with no command: the top of the loop writes the counts, and looks at the clock.
                            Err(_elapsed) => {
                                ticking = true;
                                continue;
                            }
                        },
                        #[cfg(feature = "hand-clock")]
                        Wait::Until => commands.recv().await,
                    };
                    match next {
                        Some(envelope) => Self::taken(envelope, waiting, control, &mut stopping),
                        None => stopping = true,
                    }
                }
                continue;
            }
            // Batches are in flight and nothing can be sent yet: wait for one to end, or for a command.
            let listening = !stopping && control.is_none() && waiting.len() < WALL_BATCH_ACTS;
            match self.pipe.wake(if listening { Some(&mut *commands) } else { None }).await {
                Woken::Done(done) => self.pipe.settle(done)?,
                Woken::Lost => return Err(Refusal::WriterCrashed),
                Woken::Command(Some(envelope)) => Self::taken(envelope, waiting, control, &mut stopping),
                Woken::Command(None) => stopping = true,
            }
        }
        self.strike().await
    }

    /// Carries out an order taken between batches, with no batch in flight and no command waiting, and answers it.
    async fn ordered(&mut self, order: Control, waiting: &mut VecDeque<Pending>) -> Result<(), Refusal> {
        match order {
            Control::Founding { first, founding, answer } => {
                let result = self.found(*first, *founding).await;
                self.told(answer, result);
            }
            Control::Together { commands } => {
                self.batch(commands, waiting).await?;
                self.answer();
            }
            Control::Held { answer } => {
                let held = Ok(self.held.values().cloned().collect());
                self.told(answer, held);
            }
            Control::Looped { answer } => {
                let looped = Ok(self.memory.roster().looped().iter().copied().collect());
                self.told(answer, looped);
            }
            Control::ReadScope { agent, units, answer } => {
                let scope = self.read_scope_of(agent, units);
                self.told(answer, scope);
            }
            Control::UnitCounts { agent, answer } => {
                let counts = self.unit_counts_of(agent);
                self.told(answer, counts);
            }
            Control::Granted { agent, answer } => {
                let granted = self.granted_to(agent);
                self.told(answer, granted);
            }
            Control::Kinds { answer } => {
                let kinds = Ok(self.memory.kinds().clone());
                self.told(answer, kinds);
            }
            Control::UniqueUnit { kind, attribute, value, answer } => {
                let found = self.memory.unique_unit(&kind, attribute, &value);
                self.told(answer, found);
            }
            Control::Restore { answer } => {
                let result = self.restore().await;
                self.told(answer, result);
            }
            Control::Blocking { carried, tx, time, answer } => {
                let result = self.memory.blockers_of(&carried, tx, time);
                self.told(answer, result);
            }
            #[cfg(feature = "hand-clock")]
            Control::Minute { answer } => {
                let result = match self.timer {
                    Timer::Hand => self.strike().await,
                    Timer::Minute(_began) => Err(Refusal::TimerNotByHand),
                };
                self.told(answer, result);
            }
            Control::Erase { agent, erasure, answer } => {
                let result = self.erase(agent, erasure).await;
                self.told(answer, result);
            }
            Control::EraseAgain { transaction, answer } => {
                let result = self.again(transaction).await;
                self.told(answer, result);
            }
            Control::Reveal { role, unit, rows, answer } => {
                let result = self.revealed(&role, unit, &rows).await;
                self.told(answer, result);
            }
            Control::Effect { act, answer } => {
                let result = self.effect(&act).await;
                self.told(answer, result);
            }
            Control::Due { answer } => match self.due_now().await {
                Ok(due) => {
                    // A command of the batch that is decided again answers later: the answer is collected apart.
                    self.collecting.push(Collecting { heard: due.heard.into(), outcomes: Vec::new(), answer });
                    if !due.commands.is_empty() {
                        self.batch(due.commands, waiting).await?;
                    }
                    self.answer();
                }
                Err(failure) => self.told(answer, Err(failure)),
            },
        }
        Ok(())
    }

    /// What the writer does with an envelope it has taken: a command waits to be decided, a stop is noted, any other order is held
    /// until every command before it is answered.
    fn taken(envelope: Envelope, waiting: &mut VecDeque<Pending>, control: &mut Option<Control>, stopping: &mut bool) {
        match envelope {
            Envelope::Command { command, arrival, answer } => waiting.push_back(Pending { command: *command, arrival: *arrival, answer }),
            Envelope::Control(order) => *control = Some(order),
            Envelope::Stop => *stopping = true,
        }
    }
}
