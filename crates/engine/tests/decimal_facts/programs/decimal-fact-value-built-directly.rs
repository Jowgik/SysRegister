// expect: E0603 private
// The Decimal variant of a fact value is non_exhaustive: outside base a decimal fact is made only by `FactValue::decimal`.
pub fn wrong(held: base::decimal::Decimal) -> base::fact::FactValue { base::fact::FactValue::Decimal(held) }
