//! Which of an action's facts are a kind version it carries.

use crate::command::act_fact::ActFact;
use crate::command::content::Content;
use crate::kind_rules::carried::Carried;
use crate::kind_rules::ending::KindEnd;
use base::id::Uuid;

impl Content {
    /// The attributes of the facts the action states that are its own: the facts of a kind version it carries, and of a step of a kind's
    /// end it takes, are the engine's.
    pub(crate) fn action_attributes(&self) -> Vec<Uuid> {
        self.action_facts.stated().map(ActFact::attribute).filter(|attribute| !Carried::owns(*attribute) && !KindEnd::owns(*attribute)).collect()
    }

    /// Whether the act's action carries a kind version (`kind_rules::carried`) or takes a step of a kind's end (`kind_rules::ending`): such
    /// an act changes the wall's kinds, so it is an act that changes something, and it is the operation Declare (design.md 4.7).
    pub(crate) fn carries_kind(&self) -> bool {
        Carried::marked(&self.action_facts) || KindEnd::marked(&self.action_facts)
    }
}
