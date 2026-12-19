// expect: E0004 non-exhaustive patterns: `&engine::kind_rules::kinds::Held::Agent(_)` not covered
// A kind version the writer holds is a closed set (`Held`): a match over it that leaves the Agent class out does not compile, so the writer cannot judge four of the five kinds and forget the fifth.
pub fn wrong(held: &engine::kind_rules::kinds::Held) -> i64 {
    match held {
        engine::kind_rules::kinds::Held::Entity(_) => 1,
        engine::kind_rules::kinds::Held::Membership(_) => 2,
        engine::kind_rules::kinds::Held::Operation(_) => 3,
        engine::kind_rules::kinds::Held::Transaction(_) => 4,
        engine::kind_rules::kinds::Held::Trigger(_) => 5,
    }
}
