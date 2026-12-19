// expect: E0277 is not satisfied
// `overlaps` is defined for the spans of `Ranged`: a bare number is no span, so no number is asked whether it overlaps one.
pub fn wrong(left: i64, right: i64) -> operators::outcome::Outcome { operators::span::Ranged::overlaps(&left, &right) }
