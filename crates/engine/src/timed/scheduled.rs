//! The acts the scheduled kinds start.

use crate::kind_rules::act_plan::Standing;
use crate::kind_rules::kinds::{Life, WallKinds};
use crate::refusal::Refusal as EngineRefusal;
use crate::timed::fired::Fired;
use crate::timed::firing::Firing;
use crate::timed::held::Timed;
use crate::timed::next::Next;
use crate::timed::refusal::Refusal;
use crate::timed::target::Target;
use base::id::Uuid;
use base::limits::DUE_TIMES_PER_LOOK;
use trigger::source::{By, Caused};
use unit::triggers::Origin;

impl Timed {
    /// The acts the scheduled kinds start at the writer's time `now`: for each scheduled kind in force, each unit or node of the kind
    /// that `standing` holds (which of the two, `Target`, read from the kind `kinds` holds) whose due time has come and that the kind
    /// has not fired for, once for each due time, in the order of due time and then id, at most `DUE_TIMES_PER_LOOK` of a kind at one look,
    /// each numbered after the ones the kind has started. A unit or node that states no due time is not due.
    ///
    /// # Errors
    /// `FiringsBeyondCount`, `NoAutomationAgent` for a wall with none, `FollowedKindNotHeld` for a followed kind the wall no longer
    /// holds as a kind of units or nodes, or the trigger unit's refusal of a name.
    pub fn firings(&self, now: i64, standing: &impl Standing, kinds: &WallKinds) -> Result<Vec<Firing>, EngineRefusal> {
        let mut made = Vec::new();
        for kind in self.triggers.each() {
            let Origin::Scheduled { follows, due, calls } = kind.body().origin() else { continue };
            // A trigger kind whose end has come starts nothing more (design.md 4.7).
            if let Life::Retired { .. } = kinds.life(kind.name(), now) {
                continue;
            }
            let since = *self.since.get(kind.name()).ok_or(Refusal::CauseKindNotInForce)?;
            let agent = self.automation.agent()?;
            let units = Target::followed(kinds.in_force(follows).ok_or(Refusal::FollowedKindNotHeld)?)?.pinned(follows, standing);
            let mut dues: Vec<(i64, Uuid)> = Vec::new();
            for unit in units {
                let mut after = self.fired_on(kind.name(), unit);
                for _each in 0..DUE_TIMES_PER_LOOK {
                    match Self::due_of(due, since, after, standing, unit)? {
                        Next::At(next) if next <= now => {
                            dues.push((next, unit));
                            after = Fired::At(next);
                        }
                        Next::At(_) | Next::Undue => break,
                    }
                }
            }
            dues.sort_unstable();
            let mut track = self.started(kind.name())?;
            for (at, unit) in dues.into_iter().take(DUE_TIMES_PER_LOOK) {
                track = Self::one_more(track)?;
                let reading = Firing::read(calls, unit, standing)?;
                made.push(Firing { caused: Caused::new(kind.name(), kind.version(), By::TimeOn { due: at, node: unit })?, number: track, agent, call: calls.clone(), unit, reading });
            }
        }
        Ok(made)
    }
}
