// expect: compiles
// The outcome of an operator is its refusal or it holds: both cases are read, and the refusal shows its code.
pub fn right(outcome: operators::outcome::Outcome) -> Option<&'static str> {
    match outcome {
        operators::outcome::Outcome::Holds => None,
        operators::outcome::Outcome::Refused(refusal) => Some(refusal.code()),
    }
}
