//! The statement an asked fact makes under the wall's terms.

use crate::command::fact_ask::FactAsk;
use crate::declaration::Terms;
use crate::declaration::fact::CheckedFact;
use crate::declaration::refusal::FactRefusal;
use record::fact::{Stance, Statement};

impl FactAsk {
    /// The statement this fact makes, as the record unit holds it: the fact is held to the standing declaration of its
    /// attribute by the one check, its type and its limits included, and the assertion or retraction is made only from what
    /// that check returns.
    ///
    /// # Errors
    /// `AttributeNotDeclared` when no declaration stands for the attribute (JG056); the check's refusals otherwise.
    pub(crate) fn statement(&self, terms: &Terms) -> Result<Statement, FactRefusal> {
        Ok(Statement::of(self.stance.clone(), terms.admit(self.attribute, &self.value)?.into()))
    }

    /// The statement this fact makes of a structural node: held to the standing declaration of its attribute by the same one
    /// check as a unit's (`statement`), then asserted or taken back by the node's own statement.
    ///
    /// # Errors
    /// As `statement`.
    pub(crate) fn node_statement(&self, terms: &Terms) -> Result<node::fact::Statement<CheckedFact>, FactRefusal> {
        let fact = terms.admit(self.attribute, &self.value)?;
        Ok(match self.stance {
            Stance::Assert => node::fact::Statement::assert(fact),
            Stance::Retract => node::fact::Statement::retract(fact),
        })
    }
}
