//! Which of an action's facts are a kind version it carries.

use crate::command::act_fact::ActFact;
use crate::command::content::Content;
use base::id::Uuid;

impl Content {
    /// The attributes of the facts the action states that are its own: the facts of a kind version it carries are the engine's.
    pub(crate) fn action_attributes(&self) -> Vec<Uuid> {
        self.action_facts.stated().map(ActFact::attribute).filter(|attribute| !crate::kind_rules::carried::Carried::owns(*attribute)).collect()
    }

    /// Whether the act's action carries a kind version (`kind_rules::carried`): such an act changes the wall's kinds, so it is an
    /// act that changes something.
    pub(crate) fn carries_kind(&self) -> bool {
        crate::kind_rules::carried::Carried::marked(&self.action_facts)
    }
}
