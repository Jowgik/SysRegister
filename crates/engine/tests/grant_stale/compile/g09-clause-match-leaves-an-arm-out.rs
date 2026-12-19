// expect: E0004 `&Clause::Moves { .. }` not covered
// A match over the clauses names every variant.
pub fn named(clause: &engine::grant::Clause) -> i32 {
    match clause {
        engine::grant::Clause::Kind(_) => 1,
        engine::grant::Clause::Fields(_) => 2,
        engine::grant::Clause::Holds(_) => 3,
    }
}
