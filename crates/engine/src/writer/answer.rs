//! Gives each caller its answer.

use super::applying::Applying;
use super::heard::{Heard, Unheard};
use super::message::{Control, Pending};
use crate::refusal::Refusal;
use tokio::sync::oneshot;

impl Applying {
    /// An order the stopped writer will not carry out, answered with the refusal it stopped on.
    pub(super) fn refuse(&mut self, order: Control, stopping: &Refusal) {
        match order {
            Control::Founding { first: _, founding: _, answer } => self.told(answer, Err(stopping.clone())),
            Control::Together { commands } => {
                for Pending { command: _, arrival: _, answer } in commands {
                    self.told(answer, Err(stopping.clone()));
                }
            }
            Control::Held { answer } | Control::Restore { answer } => self.told(answer, Err(stopping.clone())),
            Control::Looped { answer } => self.told(answer, Err(stopping.clone())),
            Control::ReadScope { agent: _, units: _, answer } => self.told(answer, Err(stopping.clone())),
            Control::UnitCounts { agent: _, answer } => self.told(answer, Err(stopping.clone())),
            Control::Granted { agent: _, answer } => self.told(answer, Err(stopping.clone())),
            Control::Kinds { answer } => self.told(answer, Err(stopping.clone())),
            Control::UniqueUnit { kind: _, attribute: _, value: _, answer } => self.told(answer, Err(stopping.clone())),
            #[cfg(feature = "hand-clock")]
            Control::Minute { answer } => self.told(answer, Err(stopping.clone())),
            Control::Blocking { carried: _, tx: _, time: _, answer } => self.told(answer, Err(stopping.clone())),
            Control::Due { answer } => self.told(answer, Err(stopping.clone())),
            Control::Erase { agent: _, erasure: _, answer } => self.told(answer, Err(stopping.clone())),
            Control::EraseAgain { transaction: _, answer } => self.told(answer, Err(stopping.clone())),
            Control::Reveal { role: _, unit: _, rows: _, answer } => self.told(answer, Err(stopping.clone())),
            Control::Effect { act: _, answer } => self.told(answer, Err(stopping.clone())),
        }
    }

    /// `value` given to `answer`. A caller that stopped waiting has nobody to hear it; what it answers is done all the same, and
    /// the run counts it in `unheard`.
    pub(super) fn told<T>(&mut self, answer: oneshot::Sender<T>, value: T) {
        match answer.send(value) {
            Ok(()) => {}
            Err(_unheard) => {
                self.unheard = match self.unheard {
                    Unheard::Counted(count) => match count.checked_add(1) {
                        Some(more) => Unheard::Counted(more),
                        None => Unheard::Beyond,
                    },
                    Unheard::Beyond => Unheard::Beyond,
                };
            }
        }
    }

    /// Give each answer held to its caller (`told`), then each `Due` order whose acts are all answered its outcomes, in order; the
    /// first failure is its answer when there is one.
    pub(super) fn answer(&mut self) {
        for Heard { outcome, answer } in std::mem::take(&mut self.heard) {
            self.told(answer, outcome);
        }
        for mut collecting in std::mem::take(&mut self.collecting) {
            let ended = loop {
                let Some(mut next) = collecting.heard.pop_front() else {
                    break Some(Ok(std::mem::take(&mut collecting.outcomes)));
                };
                match next.try_recv() {
                    Ok(Ok(outcome)) => collecting.outcomes.push(outcome),
                    Ok(Err(failure)) => break Some(Err(failure)),
                    Err(oneshot::error::TryRecvError::Closed) => break Some(Err(Refusal::AnswerLost)),
                    Err(oneshot::error::TryRecvError::Empty) => {
                        collecting.heard.push_front(next);
                        break None;
                    }
                }
            };
            match ended {
                Some(answered) => self.told(collecting.answer, answered),
                None => self.collecting.push(collecting),
            }
        }
    }
}
