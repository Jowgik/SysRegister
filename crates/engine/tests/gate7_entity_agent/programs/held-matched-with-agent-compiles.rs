// expect: compiles
// Beside the program above: every class of `Held` named, the Agent among them.
pub fn right(held: &engine::kind_rules::kinds::Held) -> i64 {
    match held {
        engine::kind_rules::kinds::Held::Agent(_) => 0,
        engine::kind_rules::kinds::Held::Entity(_) => 1,
        engine::kind_rules::kinds::Held::Membership(_) => 2,
        engine::kind_rules::kinds::Held::Operation(_) => 3,
        engine::kind_rules::kinds::Held::Transaction(_) => 4,
        engine::kind_rules::kinds::Held::Trigger(_) => 5,
    }
}
