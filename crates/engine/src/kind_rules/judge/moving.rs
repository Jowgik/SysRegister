//! Makes the move of an amount from a declared measure.

use crate::kind_rules::judge::declared::Declared;

impl Declared {
    /// The move of `amount` in the measure, through the one parser of an amount.
    ///
    /// # Errors
    /// `AmountOutOfRange` (the abstract unit's) for the lowest i64, which has no negation.
    pub const fn moving(self, amount: i64) -> Result<record::path::Move, record::refusal::Refusal> {
        record::path::Move::declared(self.measure, amount, self.from, self.to)
    }
}
