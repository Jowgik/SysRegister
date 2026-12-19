// expect: compiles
// a scope is made by `open` and `within`, and a match over the clauses names every one.
pub fn made(measure: base::id::Uuid) -> engine::grant::Clauses {
    engine::grant::Clauses::open().within(engine::grant::Clause::Moves { measure, at_most: 100 })
}
pub fn named(clause: &engine::grant::Clause) -> i32 {
    match clause {
        engine::grant::Clause::Kind(_) => 1,
        engine::grant::Clause::Fields(_) => 2,
        engine::grant::Clause::Holds(_) => 3,
        engine::grant::Clause::Moves { .. } => 4,
    }
}
