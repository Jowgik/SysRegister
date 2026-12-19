// expect: compiles
// Beside operator-overlaps-on-an-integer.rs: two spans of time, and two spans of amounts, each of its own type.
pub fn right(
    left: &operators::span::TimeSpan,
    right: &operators::span::TimeSpan,
    from: &operators::span::AmountSpan,
    to: &operators::span::AmountSpan,
) -> (operators::outcome::Outcome, operators::outcome::Outcome) {
    (operators::span::Ranged::overlaps(left, right), operators::span::Ranged::overlaps(from, to))
}
