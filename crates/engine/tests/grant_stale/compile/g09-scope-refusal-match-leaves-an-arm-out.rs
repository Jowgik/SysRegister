// expect: E0004 `ScopeRefusal::MovesOver` not covered
// A match over the scope's refusals names every variant, so a clause added is a build error here.
pub fn code(refusal: engine::grant::refusal::ScopeRefusal) -> i32 {
    match refusal {
        engine::grant::refusal::ScopeRefusal::KindOutside => 1,
        engine::grant::refusal::ScopeRefusal::FieldOutside => 2,
        engine::grant::refusal::ScopeRefusal::HoldsNot(_) => 3,
    }
}
