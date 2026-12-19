// expect: compiles
// Beside operator-set-is-closed.rs: every operator named.
pub fn right(operator: operators::rule::Operator) -> bool {
    match operator {
        operators::rule::Operator::Equal
        | operators::rule::Operator::NotEqual
        | operators::rule::Operator::LessThan
        | operators::rule::Operator::LessThanOrEqual
        | operators::rule::Operator::GreaterThan
        | operators::rule::Operator::GreaterThanOrEqual
        | operators::rule::Operator::Between => true,
        operators::rule::Operator::Overlaps | operators::rule::Operator::Disjoint | operators::rule::Operator::Contains | operators::rule::Operator::Adjacent => false,
        operators::rule::Operator::Implies => false,
    }
}
