// expect: E0369 binary operation
// A decimal has one order, `Decimal::compare`: it has no `PartialOrd`, so `<` is no second order beside it.
pub fn wrong(left: base::decimal::Decimal, right: base::decimal::Decimal) -> bool { left < right }
