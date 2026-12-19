// expect: E0277 is not satisfied
// founder-rulings.md, Decided 2026-11-15d, (6): no conversion makes a checked fact; a fact of a caller's own is turned into
// one only by the declaration check (`FactDeclaration::check`, `Terms::admit`, `Terms::node_fact`).
pub fn wrong(attribute: base::id::Uuid) -> engine::declaration::fact::CheckedFact {
    engine::declaration::fact::CheckedFact::from(base::fact::Fact::of(attribute, base::fact::FactValue::yes_no(true)))
}
