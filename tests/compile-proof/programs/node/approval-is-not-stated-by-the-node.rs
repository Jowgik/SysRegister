// expect: E0599 no method named `stated` found
// founder-rulings.md, Decided 2026-11-15d, (6): the old door was `Decision::stated`, a public maker of an approval with no
// check of its declaration. The node atom makes no approval: an approval is made only by the engine's declaration check
// (`engine::declaration::fact::FactDeclaration::approve`).
pub fn wrong(attribute: base::id::Uuid) {
    let _approval = node::fact::Decision::Approved.stated(attribute);
}
