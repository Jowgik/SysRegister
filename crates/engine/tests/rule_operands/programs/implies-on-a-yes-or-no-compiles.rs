// expect: compiles
pub fn holds() -> operators::outcome::Outcome {
    operators::compare::Logical::implies(true, false)
}
