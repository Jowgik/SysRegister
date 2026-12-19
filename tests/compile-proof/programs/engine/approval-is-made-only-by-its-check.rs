// expect: E0599 no method named `stated` found
// founder-rulings.md, Decided 2026-11-15d, (6): an approval is the decision checked against the declaration of its attribute,
// made only by `FactDeclaration::approve`, its fields private. The old door, `Decision::stated`, which made one with no check,
// is not a program.
pub fn wrong(attribute: base::id::Uuid) -> engine::declaration::fact::Approval {
    node::fact::Decision::Approved.stated(attribute)
}
