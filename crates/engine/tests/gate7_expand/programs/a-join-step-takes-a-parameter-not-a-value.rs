// expect: E0308 mismatched types
// The fact a Join step states on its node takes its value from a parameter of the operation, named; a value written in the step is not one.
pub fn wrong(attribute: base::id::Uuid, value: base::fact::FactValue) -> Result<unit::operations::Bound, unit::refusal::Refusal> {
    unit::operations::Bound::join("group", "unit", &[], &[(attribute, value)])
}
