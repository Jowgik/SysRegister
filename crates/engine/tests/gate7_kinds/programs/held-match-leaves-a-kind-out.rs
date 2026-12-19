// expect: E0004 non-exhaustive patterns: `&engine::kind_rules::kinds::Held::Transaction(_)` not covered
// The kind versions a wall holds are a closed set (`Held`): a match over them that leaves a class out is not a program, so the one door
// through which the writer runs a kind's own checks (`Held::checks`) names every class.
pub fn wrong(held: &engine::kind_rules::kinds::Held) -> i64 {
    match held {
        engine::kind_rules::kinds::Held::Agent(_) => 1,
        engine::kind_rules::kinds::Held::Entity(_) => 2,
        engine::kind_rules::kinds::Held::Membership(_) => 3,
        engine::kind_rules::kinds::Held::Operation(_) => 4,
        engine::kind_rules::kinds::Held::Trigger(_) => 6,
    }
}
