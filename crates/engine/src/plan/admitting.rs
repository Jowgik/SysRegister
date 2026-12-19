//! The holding of an act's facts to the wall's declarations.

use crate::cause::Cause;
use crate::command::{ActFact, ActFacts};
use crate::declaration::Terms;
use crate::declaration::fact::{CheckedFact, CheckedFacts};
use crate::memory::Memory;
use crate::plan::admitted::Admitted;
use base::id::Uuid;
use node::fact::Ask;

/// The facts of a trigger, an action, a transaction and a node an act begins, each held to the wall's declarations as the
/// writer holds them in memory (design.md section 8: "Decisions read memory, never the database.").
impl Memory {
    /// The declarations that stand for the attributes `facts` name: what the one check of a node's facts reads.
    ///
    /// # Errors
    /// The refusal of `Memory::terms`.
    pub(crate) fn node_terms(&self, wall: Uuid, facts: &[Ask]) -> Result<Terms, Cause> {
        let attributes: Vec<Uuid> = facts.iter().map(Ask::attribute).collect();
        self.terms(wall, &attributes, &[])
    }

    /// The checked facts an act's node states, each made from what the command asks by the one check of a node's fact
    /// against the declaration of its attribute (`Terms::node_fact`, founder-rulings.md, Decided 2026-11-15d, (6)), or the
    /// cause that refuses the first that breaks it (JG056, JG060, the limit codes). The node takes only what this returns.
    ///
    /// # Errors
    /// The cause that refuses the first fact that breaks its declaration.
    pub(crate) fn node_facts(&self, wall: Uuid, facts: &[Ask]) -> Result<Vec<CheckedFact>, Cause> {
        let terms = self.node_terms(wall, facts)?;
        facts.iter().map(|ask| terms.node_fact(ask).map_err(Cause::of_declaration)).collect()
    }

    /// The facts a trigger, an action or a transaction states, each held to the declaration of its attribute by the one check
    /// that a record's and a node's facts meet (`Terms::admit`): the checked facts, or the cause that refuses the first
    /// that breaks the declaration (JG056 undeclared, JG060 wrong type, the limit codes).
    #[must_use]
    pub(crate) fn admitted(&self, wall: Uuid, facts: &ActFacts) -> Admitted {
        match facts {
            ActFacts::Unstated => Admitted::Checked(CheckedFacts::None),
            ActFacts::Stated(_listed) => {
                let attributes: Vec<Uuid> = facts.stated().map(ActFact::attribute).collect();
                let terms = match self.terms(wall, &attributes, &[]) {
                    Ok(terms) => terms,
                    Err(cause) => return Admitted::Refused(cause),
                };
                let mut checked = CheckedFacts::None;
                for fact in facts.stated() {
                    match terms.admit(fact.attribute(), fact.value()) {
                        Ok(passed) => checked = checked.with(passed),
                        Err(refusal) => return Admitted::Refused(Cause::of_declaration(refusal)),
                    }
                }
                Admitted::Checked(checked)
            }
        }
    }
}
