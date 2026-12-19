//! Gives the facts an act's action states to carry a version.

use crate::command::ActFact;
use crate::kind_rules::carried::attributes::{ACT, BODY, CLASS, DECLARING, NAME, PROJECT, VERSION};
use crate::kind_rules::carried::source::Source;
use crate::kind_rules::carried::version::Carried;
use crate::kind_rules::kinds::HeldKind;
use base::fact::FactValue;

impl Carried {
    /// The facts the act's action states, in the order they are read back: the six, and for a move the declaring act it carries.
    ///
    /// # Errors
    /// The fact type's refusal of a text or a number or of the declaring act's bytes.
    pub fn facts(&self) -> Result<Vec<ActFact>, base::refusal::Refusal> {
        let mut facts = vec![
            ActFact::new(ACT, FactValue::number(self.act().number())),
            ActFact::new(PROJECT, FactValue::bytes(self.project.as_bytes())?),
            ActFact::new(NAME, FactValue::text(self.held.name())?),
            ActFact::new(VERSION, FactValue::number(self.held.version())),
            ActFact::new(CLASS, FactValue::number(self.held.class().number())),
            ActFact::new(BODY, FactValue::bytes(self.held.encoded())?),
        ];
        if let (Source::Moved, Some(declaring)) = (&self.source, &self.declaring) {
            facts.push(ActFact::new(DECLARING, FactValue::bytes(declaring.encode())?));
        }
        Ok(facts)
    }
}
