// expect: compiles
// Beside act-bounded-only-by-its-ceiling-check: a caller outside the engine reads the counts an act was held to.
pub fn right(act: &engine::plan::Bounded<'_>) -> transaction::ceiling::Within {
    act.within()
}
