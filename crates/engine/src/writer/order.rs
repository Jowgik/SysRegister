//! Orders the writer to act between batches.

use super::door::Writer;
use super::message::{Control, Envelope};
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::sealing::held::HeldUnit;
use base::id::Uuid;
use tokio::sync::oneshot;

impl Writer {
    /// Read the wall again and audit it (rows' tags, the seal against the last head the sealer signed): a unit whose act now holds
    /// is restored, and the units still held out are given back. The rows themselves are restored outside the engine (it writes
    /// no update and no delete).
    ///
    /// # Errors
    /// `WriterClosed` or `AnswerLost` when the writer is gone; the refusal of the audit.
    pub async fn restore(&self) -> Result<Vec<HeldUnit>, Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox.send(Envelope::Control(Control::Restore { answer })).await.map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }

    /// The attempts timer's minute, struck by hand: the counts of unproven attempts not yet written are written now, in a
    /// database transaction of their own, as the timer writes them when no batch comes (Decided 2026-11-15c). Only a writer on
    /// `Clock::Hand` takes it; every other writer's timer is the minute itself.
    ///
    /// # Errors
    /// `TimerNotByHand` for a writer on another clock; `WriterClosed` or `AnswerLost` when the writer is gone; the database's
    /// refusal of the write, the counts kept.
    #[cfg(feature = "hand-clock")]
    pub async fn minute(&self) -> Result<(), Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox.send(Envelope::Control(Control::Minute { answer })).await.map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }

    /// Look at the wall's clock and start the act of each due time of each scheduled kind, in one batch of their own: the writer
    /// starts them itself, no key signs them, and each trigger records the kind, its version and the due time. Given back is what
    /// each came to, in the order started. A wall's writer looks at its clock by itself as well (`DUE_LOOK_WAIT`); this is the same look,
    /// asked for.
    ///
    /// # Errors
    /// `WriterClosed` or `AnswerLost` when the writer is gone; `ReplayStartsNothing` for a writer that replays a record; the
    /// failure of a command or of the clock.
    pub async fn due(&self) -> Result<Vec<Outcome>, Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox.send(Envelope::Control(Control::Due { answer })).await.map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }

    /// Destroy the keys of the personal values `erasure` names, the facts of one unit, by `agent`: erasure (design.md section 10,
    /// brief.md promise 11, ADR 0012). The record's rows and their history stay whole; only the values' keys are gone. The erasure
    /// needs the grant the wall's `End` operation names; an agent without it is refused `EraseNotGranted`. Every fact it names must
    /// be one the wall's kinds in force mark sensitive, or it is refused `EraseNotSensitive` and no key is destroyed.
    ///
    /// # Errors
    /// `EraseNotGranted` when `agent` holds no grant for erasure; `EraseNotSensitive` when a fact named is not marked sensitive;
    /// `WriterClosed` or `AnswerLost` when the writer is gone; the key service's refusal of a value it cannot destroy.
    pub async fn erase(&self, agent: Uuid, erasure: crate::keys::Erasure) -> Result<u64, Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox.send(Envelope::Control(Control::Erase { agent, erasure, answer })).await.map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }

    /// Destroy again, from the record, the keys the erasure act `transaction` destroyed once its batch committed (ADR 0012,
    /// Atomicity): its stored command is read back, and the keys of the values its erasures name, stated by the acts before it in the
    /// wall's sequence, are destroyed. A key already destroyed stays destroyed, so the retry changes nothing that was done; an act the
    /// record holds as refused destroys nothing. Nothing is written to the record.
    ///
    /// # Errors
    /// `RowNotFound` when the wall holds no act or no command of that id; `WriterClosed` or `AnswerLost` when the writer is gone; the
    /// key service's refusal.
    pub async fn erase_again(&self, transaction: Uuid) -> Result<u64, Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox.send(Envelope::Control(Control::EraseAgain { transaction, answer })).await.map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }

    /// One typed effect or outbox act, applied by the writer's one path at the writer's time and appended once to its
    /// append-only table.
    ///
    /// # Errors
    /// `OperationStateRefused` for a transition the effect or outbox state model does not allow; the abstract unit's refusal of
    /// the key or the time; `WriterClosed` or `AnswerLost` when the writer is gone; the database's refusal of the append.
    pub async fn effect(&self, act: crate::effect::EffectAct) -> Result<crate::effect::EffectAnswer, Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox.send(Envelope::Control(Control::Effect { act, answer })).await.map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }
}
