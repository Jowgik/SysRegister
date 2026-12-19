// expect: E0061 this function takes 4 arguments but 3 arguments were supplied
// An operation kind states the attributes its actions may state, as an entity kind states those of its unit's facts: a kind made with its
// parameters, grant and expansion alone is not a program.
pub fn wrong() -> Result<unit::operations::Operation, unit::refusal::Refusal> {
    let step = unit::operations::Bound::of(action::operation::Operation::Start)?;
    unit::operations::Operation::declared(&[], action::operation::Operation::Start, vec![step])
}
