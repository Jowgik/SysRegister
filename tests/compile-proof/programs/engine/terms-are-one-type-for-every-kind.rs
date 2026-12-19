// expect: compiles
// The declarations that stand, of every kind, are one type, `engine::declaration::Terms` (audit S11): one value made from the fact
// declarations and the measures alike.
pub fn right(wall: base::id::Uuid) -> Result<engine::declaration::Terms, engine::declaration::refusal::Refusal> {
    engine::declaration::Terms::of(wall, Vec::new(), &std::collections::BTreeMap::new(), Vec::new(), &std::collections::BTreeMap::new())
}
