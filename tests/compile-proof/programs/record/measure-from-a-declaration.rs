// expect: compiles
// Beside the wrong program of this crate: a measure is a new name a declaration states, or text parsed once.
pub fn right(text: &str) -> bool { base::id::parse(text).is_ok() }
pub fn issued() -> base::id::Uuid { base::id::issue() }
