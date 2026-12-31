//! Gives the facts an act's action states to carry a version.

use crate::command::ActFact;
use crate::kind_rules::carried::attributes::{ACT, BODY, CLASS, DECLARING, NAME, PROJECT, RESTORES, VERSION};
use crate::kind_rules::carried::source::Restores;
use crate::kind_rules::carried::version::Carried;
use crate::kind_rules::kinds::HeldKind;
use base::fact::FactValue;

impl Carried {
    /// The facts the act's action states, in the order they are read back: the six, for a move the declaring act it carries, and for a
    /// rollback the declaring act and the version restored.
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
        // The doors give a declaring act to a move of another project's version and to a rollback, and to no other act (`making`).
        if let Some(declaring) = &self.declaring {
            facts.push(ActFact::new(DECLARING, FactValue::bytes(declaring.encode())?));
        }
        match self.source.restores() {
            Restores::Version(version) => facts.push(ActFact::new(RESTORES, FactValue::number(version))),
            Restores::Nothing => {}
        }
        Ok(facts)
    }
}
