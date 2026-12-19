// expect: E0277 is not satisfied
// A yes or no is equal or not, never below another: `less_than` is defined for the types of `Ordered` only, so an order operator on a flag does not compile.
pub fn wrong(left: bool, right: bool) -> operators::outcome::Outcome { operators::compare::Ordered::less_than(&left, &right) }
