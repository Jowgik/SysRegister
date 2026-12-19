// expect: compiles
// Beside operator-order-on-a-flag.rs: the same operator on a type that has an order, a whole number, and on text.
pub fn right(left: i64, right: i64) -> (operators::outcome::Outcome, operators::outcome::Outcome) {
    (operators::compare::Ordered::less_than(&left, &right), operators::compare::Ordered::less_than("a", "b"))
}
