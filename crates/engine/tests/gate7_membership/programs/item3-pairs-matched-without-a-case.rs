// expect: E0004 `Pairs::Once` not covered
// Item 3: whether a pair of members may share more than one node is a closed choice: a match that leaves a case out does not compile.
pub fn wrong(pairs: unit::membership::Pairs) -> i64 {
    match pairs {
        unit::membership::Pairs::Any => 1,
    }
}
