//! Applies one typed effect or outbox act in the writer's one path.

use super::applying::Applying;
use super::ticker::Ticker;
use crate::effect::{EffectAct, EffectAnswer, EffectChange};
use crate::refusal::Refusal;

impl Applying {
    /// The writer's one effect path: the writer's time is read from its clock, the act moves the wall's effect or outbox
    /// record in memory and gives the one append-only row to keep, and the row is appended before the memory takes the move.
    /// A failed append leaves memory as it was; no other path appends to either table.
    ///
    /// # Errors
    /// `ReplayStartsNothing` for a writer that replays a record; `OperationStateRefused` for a transition the state model does
    /// not allow; the database's refusal of the append; the abstract unit's refusal of an id or a time.
    pub(super) async fn effect(&mut self, act: &EffectAct) -> Result<EffectAnswer, Refusal> {
        let at = match &self.ticker {
            Ticker::System(time) => {
                let ticket = time.ask()?;
                time.reading(ticket).await?
            }
            Ticker::Replay(acts) => {
                let _held = acts.len();
                return Err(crate::timed::refusal::Refusal::ReplayStartsNothing.into());
            }
        };
        let mut next = self.effects.clone();
        let (change, answer) = next.act(act, at)?;
        match change {
            EffectChange::Effect(row) => self.effect_events.append(&row).await?,
            EffectChange::Outbox(row) => self.outbox_events.append(&row).await?,
            EffectChange::Unchanged => {}
        }
        self.effects = next;
        Ok(answer)
    }
}
