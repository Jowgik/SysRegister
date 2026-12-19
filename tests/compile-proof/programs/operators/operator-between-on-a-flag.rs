// expect: E0277 is not satisfied
// `between` needs an order: a yes or no has none, so it has no bounds.
pub fn wrong() -> operators::outcome::Outcome { operators::compare::Ordered::between(&true, &false, &true) }
