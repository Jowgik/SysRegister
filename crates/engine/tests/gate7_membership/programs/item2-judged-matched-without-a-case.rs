// expect: E0004 `Judged::Settled` not covered
// Item 2: how firmly a count is judged is a closed choice, growing or settled: a match that leaves a case out does not compile.
pub fn wrong(judged: unit::membership::Judged) -> i64 {
    match judged {
        unit::membership::Judged::Growing => 1,
    }
}
