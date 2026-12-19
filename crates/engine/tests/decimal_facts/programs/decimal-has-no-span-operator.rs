// expect: E0277 is not satisfied
// A decimal is a point, never a span: `overlaps` is defined for the spans of `Ranged` only, so it takes no decimal.
pub fn wrong(left: &base::decimal::Decimal, right: &base::decimal::Decimal) -> operators::outcome::Outcome { operators::span::Ranged::overlaps(left, right) }
