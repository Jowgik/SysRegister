// expect: compiles
// Beside a-step-is-made-only-from-its-parts.rs: a step names its unit, its kind, and for each fact its attribute and the parameter that gives it.
pub fn right(attribute: base::id::Uuid) -> Result<unit::operations::Bound, unit::refusal::Refusal> {
    unit::operations::Bound::start("sale", "sale unit", &[(attribute, "note")])
}
