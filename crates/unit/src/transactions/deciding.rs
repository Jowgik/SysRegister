//! A transaction judged whole by its kind.

use crate::refusal::Refusal;
use crate::transactions::atomicity::Atomicity;
use crate::transactions::kind::Transaction;
use crate::transactions::part::Part;

impl Transaction {
    /// The transaction with `reason` and `parts` is applied whole or refused whole.
    ///
    /// # Errors
    /// The transaction unit's refusal of the reason (`transaction::stated_reason`, the one rule of a reason), `TransactionEmpty`,
    /// `EffectNotAllowed`, or the first refusal of a part in the order asked.
    pub fn decide(&self, reason: &str, parts: &[Part]) -> Result<(), Refusal> {
        let _stated = transaction::stated_reason(reason)?;
        if parts.is_empty() {
            return Err(Refusal::TransactionEmpty);
        }
        if parts.iter().any(|part| !self.effects.contains(&part.effect)) {
            return Err(Refusal::EffectNotAllowed);
        }
        match self.atomicity {
            Atomicity::Whole => parts.iter().try_for_each(|part| part.verdict.clone()),
        }
    }
}
