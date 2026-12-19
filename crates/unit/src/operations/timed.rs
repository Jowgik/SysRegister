//! An operation kind grown by a time guard.

use crate::operations::kind::Operation;
use crate::refusal::Refusal;
use operators::rule::Rule;

impl Operation {
    /// The operation with `rule` among its time guards (founder, 2026-11-17, "1. yes" to "Must state rules that depend on a time
    /// also hold before the timed act runs?"): a rule that compares the act's time with a fact, by the generic operators, such
    /// as a bid refused after the end time of the auction. The rule is the operators' rule value; the operation adds no kind of
    /// rule of its own.
    ///
    /// # Errors
    /// `GuardNotTimed` for a rule that reads no act time, `RuleRepeated` for a rule declared twice.
    pub fn timed(mut self, rule: Rule) -> Result<Self, Refusal> {
        self.guards.declare(&self.attributes, rule)?;
        Ok(self)
    }
}
