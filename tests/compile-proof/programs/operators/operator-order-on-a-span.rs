// expect: E0277 is not satisfied
// A span has no order, only overlap, containment and adjacency: `greater_than` does not take a span of time.
pub fn wrong(left: &operators::span::TimeSpan, right: &operators::span::TimeSpan) -> operators::outcome::Outcome { operators::compare::Ordered::greater_than(left, right) }
