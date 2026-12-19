//! An act judged by the time guards of its operation kind.

use crate::operations::kind::Operation;
use crate::refusal::Refusal;
use operators::rule::Context;

impl Operation {
    /// Every time guard holds for what `context` reads, the act's time among it. Judged before the timed act runs.
    ///
    /// # Errors
    /// `Operator` of the first guard, in the order declared, that does not hold or cannot be read.
    pub fn guarded(&self, context: &Context<'_>) -> Result<(), Refusal> {
        self.guards.judge(context)
    }
}
