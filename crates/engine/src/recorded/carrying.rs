//! Reads the kind version a stored act's command carries.

use crate::command::Sent;
use crate::kind_rules::carried::Carried;
use crate::recorded::act::Act;
use crate::recorded::carriage::Carriage;
use crate::recorded::unkept::Unkept;
use base::id::Uuid;

impl Act {
    /// The kind version the act's stored command carries, read from the facts its action states as the load reads a sealed act's
    /// (`Carried::stored`), under the wall `wall` and the act's id: for a refused act too, whose command is the one place its version
    /// is kept (design.md 9, "every command is stored whole with the act it made"; 4.7, a refused declaration is its transaction's
    /// outcome). A written command's action facts are read by the body's one translation of them (`body::action_facts`).
    ///
    /// # Errors
    /// `Unkept` when no command is stored with the act or its bytes are no command.
    pub fn carriage(&self, wall: Uuid) -> Result<Carriage, Unkept> {
        let facts = match self.sent()? {
            Sent::Made(command) => command.content().action_facts().clone(),
            Sent::Written(unparsed) => match crate::body::action_facts(&unparsed) {
                Ok(facts) => facts,
                Err(refusal) => return Ok(Carriage::Unparsed(refusal)),
            },
        };
        if !Carried::marked(&facts) {
            return Ok(Carriage::Plain);
        }
        let owned = facts.stated().filter(|fact| Carried::owns(fact.attribute())).map(|fact| (fact.attribute(), fact.value()));
        Ok(match Carried::stored(wall, self.id(), owned) {
            Ok(restored) => Carriage::Carried(Box::new(restored)),
            Err(rule) => Carriage::Unread(rule),
        })
    }
}
