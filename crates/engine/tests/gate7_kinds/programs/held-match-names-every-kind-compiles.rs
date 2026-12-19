// expect: compiles
// Beside held-match-leaves-a-kind-out.rs: the same match with every class named.
pub fn right(held: &engine::kind_rules::kinds::Held) -> i64 {
    match held {
        engine::kind_rules::kinds::Held::Agent(_) => 1,
        engine::kind_rules::kinds::Held::Entity(_) => 2,
        engine::kind_rules::kinds::Held::Membership(_) => 3,
        engine::kind_rules::kinds::Held::Operation(_) => 4,
        engine::kind_rules::kinds::Held::Transaction(_) => 5,
        engine::kind_rules::kinds::Held::Trigger(_) => 6,
    }
}
