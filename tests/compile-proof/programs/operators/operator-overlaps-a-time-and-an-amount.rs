// expect: E0308 mismatched types
// A span of time and a span of amounts are two types: one does not overlap the other.
pub fn wrong(time: &operators::span::TimeSpan, amount: &operators::span::AmountSpan) -> operators::outcome::Outcome { operators::span::Ranged::overlaps(time, amount) }
