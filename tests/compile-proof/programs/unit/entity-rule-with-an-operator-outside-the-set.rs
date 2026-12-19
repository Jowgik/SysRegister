// expect: E0599 no variant, associated function, or constant named `Matches` found for enum `Operator`
// An entity's rules are the generic operators, a closed set (founder, 2026-11-17: "we define set of generic operations allowed. the kinds and values will be only compared."): a rule of a new kind of comparison does not compile, it is not added as code.
pub fn wrong() -> operators::rule::Operator {
    operators::rule::Operator::Matches
}
