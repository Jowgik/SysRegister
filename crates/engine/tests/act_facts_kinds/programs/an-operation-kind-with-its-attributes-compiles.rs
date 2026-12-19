// expect: compiles
// The same kind made with its attributes stated.
pub fn right() -> Result<unit::operations::Operation, unit::refusal::Refusal> {
    let step = unit::operations::Bound::start("shop", "shop unit", &[])?;
    unit::operations::Operation::declared(&[], action::operation::Operation::Start, vec![step], &[])
}
