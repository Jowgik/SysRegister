//! A rule judged against what an act holds.

use super::context::Context;
use super::declared::Rule;
use super::operator::Operator;
use super::relation::Relation;
use super::sides::Sides;
use crate::outcome::Outcome;
use crate::refusal::Refusal;

impl Rule {
    /// Judge the rule against what an act holds: holds, or refused with the operator's own refusal. A rule over every two
    /// members of the node is refused with `MembersOverlap`.
    ///
    /// # Errors
    /// `FactMissing` when an operand's fact is not stated, `FactTypeWrong` when it is of another type than declared,
    /// `SpanNotAscending` when the facts of a span run backwards, `SumOverflows` for a sum and `CountOverflows` for a count past
    /// the range of an integer, `NoMembers` for a minimum or a maximum over no member; a refusal is no error, it is `Outcome::Refused`.
    pub fn check(&self, context: &Context<'_>) -> Result<Outcome, Refusal> {
        let operator = match &self.relation {
            Relation::Pairwise => return context.apart(&self.left),
            Relation::By(operator) => operator,
        };
        let left = context.resolve(&self.left)?;
        if *operator == Operator::Implies && !*left.flag()? {
            return Ok(Outcome::Holds);
        }
        match self.right.sides() {
            Sides::Bounds(low, high) => left.between_judge(low, high),
            Sides::One => operator.judge(&left, &context.resolve(&self.right)?),
        }
    }
}
