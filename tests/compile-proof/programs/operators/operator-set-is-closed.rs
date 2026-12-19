// expect: E0004 non-exhaustive patterns
// The operators are a closed set matched with no catch-all arm: a case left out is a build error, so a case added is met everywhere it is read.
pub fn wrong(operator: operators::rule::Operator) -> u8 {
    match operator {
        operators::rule::Operator::Equal => 1,
        operators::rule::Operator::NotEqual => 2,
    }
}
