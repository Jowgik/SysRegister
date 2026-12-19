//! A founding act built step by step.

use crate::command::automation::{Automating, Automation};
use crate::command::founding::Founding;
use crate::declaration::fact::FactDeclaration;
use crate::grant::Clauses;
use action::operation::Operation;

impl Founding {
    /// The founding act also starts the wall's automation agent, `automation`, with the grants it states, and the wall knows it
    /// from this act on. A founding that never calls this starts none and a fired trigger is refused on its wall.
    #[must_use]
    pub fn automated_by(mut self, automation: Automation) -> Self {
        self.automation = Automating::Agent(automation);
        self
    }

    /// The founding act declares `fact`, a fact attribute its agent kind names: the wall declares nothing before its founding act, and a
    /// kind version that names an attribute the wall does not declare is refused (JG056), so the act that carries the kind declares
    /// each attribute the kind names, with the type and limits the caller states.
    #[must_use]
    pub fn declaring(mut self, fact: FactDeclaration) -> Self {
        self.declarations.push(fact);
        self
    }

    /// The first agent holds the grant for `operation` from the founding act on.
    #[must_use]
    pub fn granting(self, operation: Operation) -> Self {
        self.granting_within(operation, Clauses::open())
    }

    /// The first agent holds the grant for `operation` from the founding act on, within `scope` (docs/design.md 4.3 and 4.5): an act
    /// it calls by this grant is refused, writing nothing, when it goes beyond a clause of the scope. A wall holds one grant node for
    /// an operation, so a second call for the same operation replaces the scope of the first.
    #[must_use]
    pub fn granting_within(mut self, operation: Operation, scope: Clauses) -> Self {
        let _replaced = self.grants.insert(operation, scope);
        self
    }
}
