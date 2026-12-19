//! What a fact may state under the declarations that stand.

use super::checked::CheckedFact;
use super::row::FactDeclarationRow;
use crate::declaration::Terms;
use crate::declaration::refusal::{FactRefusal as Refusal, Refusal as DeclarationRefusal};
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read;
use node::fact::Ask;

/// What a fact may state: the fact declarations that stand.
impl Terms {
    /// The standing declaration of `attribute`.
    fn declaring(&self, attribute: Uuid) -> Result<&FactDeclarationRow<Read>, Refusal> {
        self.facts.get(&attribute).ok_or_else(|| DeclarationRefusal::AttributeNotDeclared.into())
    }

    /// The fact of `attribute` with the value `value` states, checked against the standing declaration: the one check.
    ///
    /// # Errors
    /// `AttributeNotDeclared` when no declaration stands for the attribute (JG056); the check's refusals otherwise.
    pub fn admit(&self, attribute: Uuid, value: &FactValue) -> Result<CheckedFact, Refusal> {
        self.declaring(attribute)?.declaration.check(value)
    }

    /// Whether a fact of `attribute` may be taken back: a retraction is a fact change too, so it is held to the declaration
    /// as an assertion is.
    ///
    /// # Errors
    /// `AttributeNotDeclared` when no declaration stands for the attribute (JG056).
    pub fn declares(&self, attribute: Uuid) -> Result<(), Refusal> {
        self.declaring(attribute).map(|_row| ())
    }
}

/// The one check of what a node is asked to state (founder-rulings.md, Decided 2026-11-15d, (6)): the only maker of the
/// checked fact a node takes, from a command's ask, as from no other door.
impl Terms {
    /// The checked fact `ask` states, held to the standing declaration of its attribute: a fact by `admit`, an approval by
    /// `FactDeclaration::approve`, the same check of its yes or no.
    ///
    /// # Errors
    /// `AttributeNotDeclared` when no declaration stands for the attribute (JG056); the check's refusals otherwise.
    pub fn node_fact(&self, ask: &Ask) -> Result<CheckedFact, Refusal> {
        match ask {
            Ask::Fact { attribute, value } => self.admit(*attribute, value),
            Ask::Approval { attribute, decision } => self.declaring(*attribute)?.declaration.approve(decision.clone()).map(CheckedFact::from),
        }
    }
}
