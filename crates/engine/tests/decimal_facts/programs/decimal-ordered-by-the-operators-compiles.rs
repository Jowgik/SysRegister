// expect: compiles
// The control: equal, an order operator and between take two decimals of any two scales, through the operators' own traits.
pub fn right(rate: &base::decimal::Decimal, ceiling: &base::decimal::Decimal) -> [operators::outcome::Outcome; 3] {
    [operators::compare::Equatable::equal(rate, ceiling), operators::compare::Ordered::less_than_or_equal(rate, ceiling), operators::compare::Ordered::between(rate, rate, ceiling)]
}
