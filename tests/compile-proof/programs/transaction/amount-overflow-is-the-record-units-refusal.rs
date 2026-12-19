// expect: E0599 no variant, associated function, or constant named `AmountOverflow` found for enum `Refusal` in the current scope
// An amount's overflow is the record unit's refusal, passed up with its own code; the transaction unit has no second one.
pub fn wrong() -> transaction::refusal::Refusal { transaction::refusal::Refusal::AmountOverflow }
