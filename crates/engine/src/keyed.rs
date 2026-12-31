//! The origin keys one act begins and ends (design.md E1): the key rows it writes, judged against the keys the writer holds in memory.
//! The key service, which holds the walls' secrets and no origin key, is `keys`.

use crate::cause::Cause;
use crate::command::{Content, Keying};
use crate::halt::Halt;
use crate::key_meta::KeyMetaRow;
use crate::kind_rules::kinds::Held;
use crate::memory::Memory;
use base::id::Uuid;
use base::mark::Read;
use record::effect::Effect;
use std::collections::BTreeSet;
use store::stored::Sink;
use transaction::Header;
use trigger::key::{KeyEnd, KeyEndRow, KeyRow};
use trigger::refusal::Refusal as TriggerRefusal;

/// The key rows one applied act writes: the keys it begins and the ends it makes.
#[derive(Debug, Clone)]
pub struct Keyed {
    begun: Vec<KeyRow>,
    metas: Vec<KeyMetaRow>,
    ended: Vec<KeyEndRow>,
}

impl Keyed {
    /// The key rows an act makes, decided from the keys the writer holds in memory (design.md section 8: "Decisions read memory,
    /// never the database."), which hold every earlier act of the batch: a key begins at the act's time with an id the wall does
    /// not hold, a key ends once, after it began.
    ///
    /// # Errors
    /// `Halt::Rule` with the trigger unit's refusal (`KeyIdAmbiguous`, `KeyUnknown`, `KeyEnded`, `KeyEndsBeforeStart`); the
    /// engine's failure when the rows memory holds do not fold to a set of keys.
    pub(crate) fn of(by: &Header<Cause, base::mark::Lent>, content: &Content, memory: &Memory) -> Result<Self, Halt> {
        let mut made = Self { begun: Vec::new(), metas: Vec::new(), ended: Vec::new() };
        if content.keyings().is_empty() {
            return Ok(made);
        }
        let held = memory.origin_keys(by.wall())?;
        let (wall, tx, at) = (by.wall(), by.id(), by.time());
        let mut begun: BTreeSet<Uuid> = BTreeSet::new();
        let mut ended: BTreeSet<Uuid> = BTreeSet::new();
        for keying in content.keyings() {
            match keying {
                Keying::Begin(public) => {
                    if !Self::started_agent(memory, public.agent()) {
                        return Err(Halt::Rule(Cause::Trigger(TriggerRefusal::KeyAgentNotStarted)));
                    }
                    if held.holds(public.id()) || !begun.insert(public.id()) {
                        return Err(Halt::Rule(Cause::Trigger(TriggerRefusal::KeyIdAmbiguous)));
                    }
                    if held.holds_public_for_another(public) {
                        return Err(Halt::Rule(Cause::Trigger(TriggerRefusal::KeyPublicKeyHeld)));
                    }
                    made.begun.push(KeyRow::new(wall, tx, (**public).clone(), at).map_err(|refused| Halt::Rule(Cause::Trigger(refused)))?);
                }
                Keying::Named { public, meta } => {
                    if !Self::started_agent(memory, public.agent()) {
                        return Err(Halt::Rule(Cause::Trigger(TriggerRefusal::KeyAgentNotStarted)));
                    }
                    if held.holds(public.id()) || !begun.insert(public.id()) {
                        return Err(Halt::Rule(Cause::Trigger(TriggerRefusal::KeyIdAmbiguous)));
                    }
                    if held.holds_public_for_another(public) {
                        return Err(Halt::Rule(Cause::Trigger(TriggerRefusal::KeyPublicKeyHeld)));
                    }
                    made.begun.push(KeyRow::named(wall, tx, (**public).clone(), at, (**meta).clone()));
                    made.metas.push(KeyMetaRow::new(wall, public.id(), (**meta).clone()));
                }
                Keying::End(id) => {
                    let key = held.named(*id).map_err(|unknown| Halt::Rule(Cause::Trigger(unknown)))?;
                    if matches!(key.validity().end(), KeyEnd::Ended(_)) || !ended.insert(*id) {
                        return Err(Halt::Rule(Cause::Trigger(TriggerRefusal::KeyEnded)));
                    }
                    if at <= key.validity().start() {
                        return Err(Halt::Rule(Cause::Trigger(TriggerRefusal::KeyEndsBeforeStart)));
                    }
                    made.ended.push(KeyEndRow::new(wall, tx, *id, at).map_err(|refused| Halt::Rule(Cause::Trigger(refused)))?);
                }
            }
        }
        Ok(made)
    }

    /// Whether `agent` is a unit the wall started under a kind of the Agent class, read from the writer's memory: the one check that a
    /// key names an actor of the wall (ADR 0009: "Every later agent starts on the same wall by an act that starts an Agent unit under
    /// the generic Agent kind"; docs/defects.md row 138). A key names the agent it signs as, so a key for an id the wall never started,
    /// or for a unit of another class, is refused `KeyAgentNotStarted`.
    fn started_agent(memory: &Memory, agent: Uuid) -> bool {
        memory.starts_among(&[agent]).iter().any(|start| match memory.kinds().in_force(start.under().name()) {
            Some(Held::Agent(_)) => true,
            Some(Held::Entity(_) | Held::Membership(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_)) | None => false,
        })
    }

    /// The rows the act wrote, as the store holds them once written: what the writer's memory keeps of them.
    pub(crate) fn kept(&self) -> (Vec<KeyRow<Read>>, Vec<KeyEndRow<Read>>) {
        (self.begun.iter().map(KeyRow::kept).collect(), self.ended.iter().map(KeyEndRow::kept).collect())
    }

    /// What the keys of `content` do to the record: beginning or ending a key is a change, like a start or a path (design.md
    /// section 2). Asked of the command, so it is known before the transaction exists: each keying makes a row or refuses the act.
    pub(crate) fn changes(content: &Content) -> Effect {
        if content.keyings().is_empty() { Effect::Nothing } else { Effect::Changes }
    }

    /// Put each row, the beginnings before the ends that name them.
    ///
    /// # Errors
    /// The sink's refusal of a row.
    pub(crate) fn put_into<K: Sink>(&self, sink: &mut K) -> Result<(), K::Refusal> {
        let Self { begun, metas, ended } = self;
        for row in begun {
            sink.put(row)?;
        }
        for row in metas {
            sink.put(row)?;
        }
        for row in ended {
            sink.put(row)?;
        }
        Ok(())
    }
}
