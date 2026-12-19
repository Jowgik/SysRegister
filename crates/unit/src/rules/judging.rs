//! An act judged by the rules a kind declares.

use crate::refusal::Refusal;
use crate::rules::held::Rules;
use operators::outcome::Outcome;
use operators::rule::Context;

impl Rules {
    /// Every rule holds for what `context` reads, judged in the order declared.
    ///
    /// # Errors
    /// `Operator` of the first rule that does not hold or cannot be read (a fact missing, of another type than declared).
    pub fn judge(&self, context: &Context<'_>) -> Result<(), Refusal> {
        for rule in &self.held {
            match rule.check(context)? {
                Outcome::Holds => {}
                Outcome::Refused(refusal) => return Err(Refusal::Operator(refusal)),
            }
        }
        Ok(())
    }
}
