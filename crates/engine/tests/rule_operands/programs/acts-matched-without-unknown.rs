// expect: E0004 non-exhaustive patterns
pub fn given(acts: &operators::rule::Acts<'_>) -> bool {
    match acts {
        operators::rule::Acts::Known { .. } => true,
    }
}
