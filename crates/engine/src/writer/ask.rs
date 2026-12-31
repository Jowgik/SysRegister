//! Asks the writer what its memory answers.

use super::door::Writer;
use super::message::{Control, Envelope};
use crate::kind_rules::carried::Carried;
use crate::refusal::Refusal;
use crate::sealing::held::HeldUnit;
use base::id::Uuid;
use std::collections::BTreeMap;
use tokio::sync::oneshot;

impl Writer {
    /// The units held out now, each named with the act whose row fails.
    ///
    /// # Errors
    /// `WriterClosed` or `AnswerLost` when the writer is gone.
    pub async fn held(&self) -> Result<Vec<HeldUnit>, Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox.send(Envelope::Control(Control::Held { answer })).await.map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }

    /// The read scope of the agent `agent` over `units` (the unit a single read asks, or every unit a list would list), decided from the
    /// writer's memory as an act's grants are: the attributes its read grants open, and which of `units` it owns or holds authority over;
    /// an agent holding no read grant is refused with the node unit's `NotGranted`. Every read is an agent's of the wall (ADR 0017).
    ///
    /// # Errors
    /// `NotGranted` when the agent holds no read grant; `WriterClosed` or `AnswerLost` when the writer is gone.
    pub async fn read_scope(&self, agent: Uuid, units: Vec<Uuid>) -> Result<crate::grant::ReadScope, Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox.send(Envelope::Control(Control::ReadScope { agent, units, answer })).await.map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }

    /// How many units of each kind the agent `agent` reaches, by the kind's name, decided from the writer's memory as a read's scope is
    /// (`read_scope_of`); no row is read.
    ///
    /// # Errors
    /// `NotGranted` when the agent holds no read grant; `WriterClosed` or `AnswerLost` when the writer is gone.
    pub async fn unit_counts(&self, agent: Uuid) -> Result<BTreeMap<String, usize>, Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox.send(Envelope::Control(Control::UnitCounts { agent, answer })).await.map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }

    /// `agent` holds a grant of the wall, whatever operation it names, decided from the writer's memory as an act's grants are: an agent
    /// whose every grant was taken back, and one that was never given any, is refused; no row is read.
    ///
    /// # Errors
    /// `NotGranted` when the agent holds no grant; `WriterClosed` or `AnswerLost` when the writer is gone.
    pub async fn granted(&self, agent: Uuid) -> Result<(), Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox.send(Envelope::Control(Control::Granted { agent, answer })).await.map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }

    /// The kinds the wall holds in force, as the writer's memory holds them: what a stored command is read back under (`Walls::calls_of`),
    /// with no row read.
    ///
    /// # Errors
    /// `WriterClosed` or `AnswerLost` when the writer is gone.
    pub async fn kinds(&self) -> Result<crate::kind_rules::kinds::WallKinds, Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox.send(Envelope::Control(Control::Kinds { answer })).await.map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }

    /// The unit of `kind` holding `value` as its fact `attribute`, when the kind declares that fact unique: one keyed read of the
    /// writer's memory's unique-mark index, with no row read.
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` for a kind the wall does not hold; `AttributeNotInKind` for a fact the kind does not mark unique;
    /// `WriterClosed` or `AnswerLost` when the writer is gone.
    pub async fn unique_unit(&self, kind: &str, attribute: Uuid, value: base::fact::FactValue) -> Result<Option<Uuid>, Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox
            .send(Envelope::Control(Control::UniqueUnit { kind: kind.to_owned(), attribute, value, answer }))
            .await
            .map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }

    /// The nodes whose stored members form a nesting loop, each named once, in order: held out until their rows are restored,
    /// never read, while the rest of the wall reads and writes (docs/design.md section 11; founder-rulings.md#place, "A").
    ///
    /// # Errors
    /// `WriterClosed` or `AnswerLost` when the writer is gone.
    pub async fn looped(&self) -> Result<Vec<Uuid>, Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox.send(Envelope::Control(Control::Looped { answer })).await.map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }

    /// Every unit and node of the wall that blocks the move `carried` makes as the act `tx` at its time `time`, in the order of their
    /// ids: the ones a refusal `MoveBreaksUnit` of the same move is for, read from the writer's memory in its turn. A move no unit
    /// blocks gives none.
    ///
    /// # Errors
    /// `WriterClosed` or `AnswerLost` when the writer is gone; the rule that refuses the move before any unit is read.
    pub async fn blocking(&self, carried: Carried, tx: Uuid, time: i64) -> Result<Vec<Uuid>, Refusal> {
        let (answer, heard) = oneshot::channel();
        self.running.inbox.send(Envelope::Control(Control::Blocking { carried: Box::new(carried), tx, time, answer })).await.map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }

    /// The sensitive values among `rows`, the fact rows of `unit`, opened with the wall's key for `role`, the service role proven
    /// for this wall (founder, 2026-11-27: "we need the same as supabase"): read in the writer's turn, from its memory's
    /// declarations, and never stored.
    ///
    /// # Errors
    /// `ClaimOfAnotherWall` when the role is another wall's; `ValueErased` for a value whose key the key service no longer holds;
    /// `ValueSealFailed` for one that cannot be read; `WriterClosed` or `AnswerLost` when the writer is gone.
    pub async fn reveal(&self, role: &crate::opening::ServiceRole, unit: Uuid, rows: Vec<crate::opening::SealedRow>) -> Result<crate::opening::Revealed, Refusal> {
        let role = role.for_wall(self.wall)?;
        let (answer, heard) = oneshot::channel();
        self.running.inbox.send(Envelope::Control(Control::Reveal { role, unit, rows, answer })).await.map_err(|_closed| self.running.gone())?;
        heard.await.map_err(|_lost| Refusal::AnswerLost)?
    }
}
