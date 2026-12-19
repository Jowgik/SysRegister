// expect: E0451 private
// A decimal's units and scale are private fields: no decimal is made without its parser, so none holds the lowest i64.
pub fn wrong() -> base::decimal::Decimal { base::decimal::Decimal { units: 1, scale: base::decimal::Scale::S0 } }
