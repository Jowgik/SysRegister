//! Holds an act to the wall's platform administration agent (ADR 0017; founder, 2026-12-21: "then C").

use super::applying::Applying;
use crate::command::{Content, Founds, Keying};
use crate::timed::administration::Administration;
use trigger::Proven;
use trigger::refusal::Refusal as TriggerRefusal;

impl Applying {
    /// The act held to the wall's platform administration agent, read from the record alone (the act that started it, `Timed::founded`,
    /// and the wall's own key rows, `self.origin`), so the writer and the wall's replay decide it the same: a wall starts one
    /// administration agent; and that agent begins a key only while no key of another agent of the wall stands, which is a wall whose
    /// delete ended every developer key and the keeper's (ADR 0011:12), the one wall a restore begins new keys on (ADR 0017:31). Any
    /// other act of the agent, and every act of another agent, is held here to nothing more.
    ///
    /// # Errors
    /// `AdministrationStartedAgain`; `AdministrationKeyWhileOthersStand`.
    pub(super) fn administered(&self, trigger: &Proven, content: &Content) -> Result<(), TriggerRefusal> {
        let administration = self.timed.administration();
        match (content.founding(), &administration) {
            (Founds::Administers(_), Administration::Agent(_)) => return Err(TriggerRefusal::AdministrationStartedAgain),
            (Founds::Administers(_), Administration::Unstarted) | (Founds::Not | Founds::Wall | Founds::Automated(_), Administration::Agent(_) | Administration::Unstarted) => {}
        }
        let begins = content.keyings().iter().any(|keying| match keying {
            Keying::Begin(_public) | Keying::Named { public: _public, meta: _ } => true,
            Keying::End(_key) => false,
        });
        match administration {
            Administration::Agent(agent) if agent == trigger.agent() && begins && self.origin.others_stand(agent) => Err(TriggerRefusal::AdministrationKeyWhileOthersStand),
            Administration::Agent(_) | Administration::Unstarted => Ok(()),
        }
    }
}
