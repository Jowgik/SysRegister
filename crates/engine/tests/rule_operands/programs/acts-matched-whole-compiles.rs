// expect: compiles
pub fn given(acts: &operators::rule::Acts) -> bool {
    match acts {
        operators::rule::Acts::Known { .. } => true,
        operators::rule::Acts::Unknown => false,
    }
}
