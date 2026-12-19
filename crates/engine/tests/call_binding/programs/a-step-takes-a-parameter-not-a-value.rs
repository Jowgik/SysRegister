// expect: E0308 `?` operator has incompatible types
// A fact of a step takes its value from a parameter of the operation, named; a value written in the step is not a parameter.
pub fn wrong(attribute: base::id::Uuid) -> Result<unit::operations::Bound, unit::refusal::Refusal> {
    unit::operations::Bound::start("sale", "sale unit", &[(attribute, base::fact::FactValue::text("a note")?)])
}
