//! A rule, made only by its declaration.

use super::operand::Operand;
use super::operator::Operator;
use super::relation::Relation;
use crate::refusal::Refusal;

/// A rule among values: made only by `declared`, which refuses an operator that does not apply to its operands' type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub(super) left: Operand,
    pub(super) relation: Relation,
    pub(super) right: Operand,
}

impl Rule {
    /// Whether the rule reads the act's time on either side: what makes it a time guard.
    #[must_use]
    pub const fn reads_time(&self) -> bool {
        matches!(self.left, Operand::ActTime) || matches!(self.right, Operand::ActTime)
    }

    /// The rule `left operator right`.
    ///
    /// # Errors
    /// `OperatorNotForType` when the operator is not defined for the operands' type; `OperandTypesDiffer` when the two sides
    /// are of different types; `BoundsMisplaced` for bounds anywhere but the right of `between`, or none there;
    /// `BoundsNotAscending` for stated bounds that run backwards; `FoldNotForType` for a sum, minimum or maximum of a type it
    /// cannot fold; `NodeRuleNeedsMemberSpan` for a peer anywhere but the span of the right of `disjoint` against a member's span.
    pub fn declared(left: Operand, operator: Operator, right: Operand) -> Result<Self, Refusal> {
        left.made()?;
        right.made()?;
        let relation = Self::relation(&left, operator, &right)?;
        Ok(Self { left, relation, right })
    }

    /// The left operand.
    #[must_use]
    pub const fn left(&self) -> &Operand {
        &self.left
    }

    /// The operator.
    #[must_use]
    pub fn operator(&self) -> Operator {
        match &self.relation {
            Relation::By(operator) => operator.clone(),
            Relation::Pairwise => Operator::Disjoint,
        }
    }

    /// The right operand.
    #[must_use]
    pub const fn right(&self) -> &Operand {
        &self.right
    }
}
