//! The judgment of a trigger kind a wall moves to.

use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::refusal::Rule as KindRule;
use crate::timed::held::Timed;
use crate::timed::refusal::Refusal;
use unit::triggers::{Origin, Trigger};

impl Timed {
    /// The one judgment of a trigger kind the wall moves to: a caused kind needs the wall's automation agent, and
    /// its call holds to the kinds `kinds` holds (`call_holds`).
    ///
    /// # Errors
    /// `NoAutomationAgent` and the refusals of `call_holds`.
    pub(super) fn judged(&self, body: &Trigger, kinds: &WallKinds) -> Result<(), KindRule> {
        self.agent_for(body).map_err(KindRule::Firing)?;
        match body.origin() {
            Origin::Scheduled { follows, calls, .. } | Origin::Reacting { follows, calls } => Self::call_holds(follows, calls, kinds).map_err(KindRule::Firing),
            Origin::Signed => Ok(()),
        }
    }

    /// The refusal of a caused kind on a wall that has no automation agent to act its firings.
    pub(super) fn agent_for(&self, body: &Trigger) -> Result<(), Refusal> {
        match body.origin() {
            Origin::Reacting { .. } | Origin::Scheduled { .. } => self.automation.agent().map(|_agent| ()),
            Origin::Signed => Ok(()),
        }
    }
}
