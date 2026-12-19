//! The acts the reacting kinds start.

use crate::kind_rules::act_plan::Standing;
use crate::refusal::Refusal as EngineRefusal;
use crate::timed::firing::Firing;
use crate::timed::held::Timed;
use crate::timed::refusal::Refusal;
use base::id::Uuid;
use trigger::source::{By, Caused};
use unit::triggers::Origin;

impl Timed {
    /// The acts the reacting kinds start after the act `act` applied at `at`, which changed the units `changed`: for each kind in
    /// force that follows the kind of a changed unit and was declared at or before `at`, one act for each changed unit of that kind
    /// (its cause names the act and the unit), in the order the units changed, numbered after the ones the kind has started. The kind
    /// of a unit is what `standing` holds it realized under.
    ///
    /// # Errors
    /// `FiringsBeyondCount`, `NoAutomationAgent` for a wall with none, or the trigger unit's refusal of a name.
    pub fn reactions(&self, act: base::id::Uuid, changed: &[base::id::Uuid], at: i64, standing: &impl Standing) -> Result<Vec<Firing>, EngineRefusal> {
        let mut made = Vec::new();
        for kind in self.triggers.each() {
            let Origin::Reacting { follows, calls } = kind.body().origin() else { continue };
            let since = *self.since.get(kind.name()).ok_or(Refusal::CauseKindNotInForce)?;
            // The changed units of the followed kind, each once, in the order they changed.
            let mut seen = std::collections::BTreeSet::new();
            let followed: Vec<Uuid> = changed.iter().copied().filter(|unit| standing.pin_of(*unit).names(follows) && seen.insert(*unit)).collect();
            if since > at || followed.is_empty() {
                continue;
            }
            let agent = self.automation.agent()?;
            let mut track = self.started(kind.name())?;
            for unit in followed {
                track = Self::one_more(track)?;
                made.push(Firing { caused: Caused::new(kind.name(), kind.version(), By::ActOn { act, unit })?, number: track, agent, call: calls.clone(), unit, reading: Firing::read(calls, unit, standing)? });
            }
        }
        Ok(made)
    }
}
