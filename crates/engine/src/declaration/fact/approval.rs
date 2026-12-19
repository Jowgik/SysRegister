//! An approval, the checked decision of a deciding act.

use super::checked::CheckedFact;
use base::id::Uuid;
use node::fact::{Ask, Decision};

/// An approval: the decision of the deciding act, checked against the declaration of the attribute it is stated under, a
/// fact only a node carries. The approval unit is the deciding act's node realized and its decision a fact of that node
/// (founder-rulings.md#atoms-and-units, "is it not?"). Made only by `FactDeclaration::approve`, its fields private. Nothing
/// of a record unit takes one:
///
/// ```compile_fail,E0308
/// // An approval written as a fact of a record unit.
/// fn wrong(approval: engine::declaration::fact::Approval) -> record::fact::Statement {
///     record::fact::Statement::new(approval.attribute(), approval, record::fact::Stance::Assert)
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approval {
    pub(super) fact: CheckedFact,
    pub(super) decision: Decision,
}

impl Approval {
    /// The attribute the approval is stated under.
    #[must_use]
    pub const fn attribute(&self) -> Uuid {
        self.fact.attribute
    }

    /// The decision.
    #[must_use]
    pub fn decision(&self) -> Decision {
        self.decision.clone()
    }
}

/// The approval as the checked yes or no fact the node states.
impl From<Approval> for CheckedFact {
    fn from(approval: Approval) -> Self {
        approval.fact
    }
}

/// The approval as a command asks it: its attribute and its decision, which the writer checks again against the wall's
/// declaration when it runs the command.
impl From<Approval> for Ask {
    fn from(approval: Approval) -> Self {
        Self::Approval { attribute: approval.fact.attribute, decision: approval.decision }
    }
}